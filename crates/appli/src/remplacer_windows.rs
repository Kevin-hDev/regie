//! Sous Windows : c'est l'installateur de Régie qui la remplace, une fois qu'elle est fermée.
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::Command;

pub(crate) fn fichier(numero: &str) -> String {
    format!("Regie_{numero}_windows_x64-setup.exe")
}

/// Seule une Régie installée a son programme de désinstallation à côté d'elle.
pub(crate) fn possible() -> bool {
    std::env::current_exe().is_ok_and(|programme| programme.with_file_name("uninstall.exe").is_file())
}

/// `/P` : une petite barre d'avancement, sans rien à cliquer. `/S` : rien du tout. `/R` : Régie rouverte, si tout s'est bien passé.
pub(crate) fn installer(fichier: &Path, _numero: &str, rouvrir: bool) -> io::Result<Option<Command>> {
    let mut commande = Command::new(fichier);
    commande.args(if rouvrir { ["/P", "/R", "/UPDATE"].as_slice() } else { &["/S", "/UPDATE"] });
    Ok(Some(commande))
}

/// L'installateur attend déjà que l'ancienne Régie soit fermée.
pub(crate) fn attendre(_ancienne: Option<OsString>) {}

#[cfg(test)]
mod essais {
    #[test]
    fn le_nom_demande_est_celui_qui_est_publie() {
        assert!(include_str!("../../../outils/preparer-version.sh").contains(&format!("\"{}\"", super::fichier("${numero}"))));
    }
}
