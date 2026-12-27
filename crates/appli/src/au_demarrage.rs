//! L'ouverture avec le Mac : un fichier que macOS lit au début de chaque session. L'écrire ou l'effacer n'ouvre ni ne ferme rien.
use crate::xml::echapper;
use crate::AU_DEMARRAGE;
use std::path::{Path, PathBuf};
use std::{fs, io};

pub(crate) struct AuDemarrage {
    fichier: PathBuf,
    identifiant: String,
}

impl AuDemarrage {
    pub(crate) fn new(personnel: &Path, identifiant: &str) -> Self {
        Self { fichier: personnel.join("Library/LaunchAgents").join(format!("{identifiant}.plist")), identifiant: identifiant.into() }
    }

    pub(crate) fn pose(&self) -> io::Result<bool> {
        self.fichier.try_exists()
    }

    /// Sans effet s'il dit déjà la même chose : à chaque écriture, macOS peut prévenir l'utilisateur.
    pub(crate) fn poser(&self, programme: &Path) -> io::Result<()> {
        // Un chemin qui ne s'écrit pas en texte désignerait un autre programme.
        let programme = programme.to_str().filter(|p| !p.contains(char::is_control)).ok_or(io::ErrorKind::InvalidInput)?;
        let voulu = contenu(programme, &self.identifiant);
        if fs::read_to_string(&self.fichier).is_ok_and(|ecrit| ecrit == voulu) {
            return Ok(());
        }
        if let Some(dossier) = self.fichier.parent() {
            fs::create_dir_all(dossier)?;
        }
        // macOS ne lit que les `.plist` : coupée ici, l'écriture ne laisse rien qui serve.
        let neuf = self.fichier.with_extension("neuf");
        fs::write(&neuf, voulu)?;
        fs::rename(&neuf, &self.fichier)
    }

    pub(crate) fn retirer(&self) -> io::Result<()> {
        match fs::remove_file(&self.fichier) {
            Err(cause) if cause.kind() != io::ErrorKind::NotFound => Err(cause),
            _ => Ok(()),
        }
    }
}

/// `AssociatedBundleIdentifiers` : les réglages du Mac y montrent le nom de Régie.
/// `AbandonProcessGroup` : sans lui, macOS arrêterait avec Régie la commande qui la rouvre après une mise à jour.
fn contenu(programme: &str, identifiant: &str) -> String {
    let (programme, identifiant) = (echapper(programme), echapper(identifiant));
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{identifiant}</string>
	<key>AssociatedBundleIdentifiers</key>
	<string>{identifiant}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{programme}</string>
		<string>{AU_DEMARRAGE}</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>AbandonProcessGroup</key>
	<true/>
	<key>ProcessType</key>
	<string>Interactive</string>
</dict>
</plist>
"#
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod essais {
    use super::*;
    use std::process::Command;

    const PROGRAMME: &str = "/Applications/Mes applis & été/Régie.app/Contents/MacOS/regie";

    fn neuf(dossier: &Path) -> AuDemarrage {
        AuDemarrage::new(dossier, "exemple.regie")
    }

    /// Relu par l'outil du Mac, celui-là même qui le lira.
    #[test]
    fn le_fichier_dit_exactement_le_programme_malgre_espace_accent_et_esperluette() {
        let dossier = tempfile::tempdir().unwrap();
        let demarrage = neuf(dossier.path());
        assert!(!demarrage.pose().unwrap());
        demarrage.poser(Path::new(PROGRAMME)).unwrap();
        assert!(demarrage.pose().unwrap());
        assert_eq!(demarrage.fichier, dossier.path().join("Library/LaunchAgents/exemple.regie.plist"));
        let ecrit = fs::read_to_string(&demarrage.fichier).unwrap();
        assert!(ecrit.contains("<string>/Applications/Mes applis &amp; été/Régie.app/Contents/MacOS/regie</string>\n\t\t<string>--au-demarrage</string>"), "{ecrit}");
        let sortie = Command::new("/usr/bin/plutil").args(["-convert", "json", "-o", "-"]).arg(&demarrage.fichier).output().unwrap();
        let lu: serde_json::Value = serde_json::from_slice(&sortie.stdout).unwrap();
        let voulu = serde_json::json!({
            "Label": "exemple.regie", "AssociatedBundleIdentifiers": "exemple.regie", "ProgramArguments": [PROGRAMME, "--au-demarrage"],
            "RunAtLoad": true, "AbandonProcessGroup": true, "ProcessType": "Interactive",
        });
        assert_eq!(lu, voulu);
        // Rien d'autre ne reste à côté.
        assert_eq!(fs::read_dir(dossier.path().join("Library/LaunchAgents")).unwrap().count(), 1);
    }

    #[test]
    fn une_appli_deplacee_change_le_fichier_et_la_meme_n_y_touche_pas() {
        let dossier = tempfile::tempdir().unwrap();
        let demarrage = neuf(dossier.path());
        demarrage.poser(Path::new(PROGRAMME)).unwrap();
        let date = || fs::metadata(&demarrage.fichier).unwrap().modified().unwrap();
        let avant = date();
        demarrage.poser(Path::new(PROGRAMME)).unwrap();
        assert_eq!(date(), avant);
        demarrage.poser(Path::new("/Ailleurs/Régie.app/Contents/MacOS/regie")).unwrap();
        assert!(fs::read_to_string(&demarrage.fichier).unwrap().contains("<string>/Ailleurs/"));
    }

    #[test]
    fn retirer_deux_fois_ne_se_plaint_pas() {
        let dossier = tempfile::tempdir().unwrap();
        let demarrage = neuf(dossier.path());
        demarrage.poser(Path::new(PROGRAMME)).unwrap();
        demarrage.retirer().unwrap();
        demarrage.retirer().unwrap();
        assert!(!demarrage.pose().unwrap());
        assert!(demarrage.poser(Path::new("/un\nchemin")).is_err());
        assert!(!demarrage.pose().unwrap());
    }
}
