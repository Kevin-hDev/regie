//! Le fichier reçu vient-il bien de Régie ? Sa signature le dit ; sans elle, rien ne s'installe.
use crate::erreurs::disque;
use crate::programmes::arrete;
use base64::prelude::{Engine, BASE64_STANDARD};
use minisign_verify::{PublicKey, Signature};
use regie_formats::Erreur;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// `cle` et `signature` : telles que `tauri signer` les écrit, un texte minisign en base64.
pub(super) fn vient_de_regie(fichier: &Path, nom: &str, signature: &str, cle: &str, arret: &AtomicBool) -> Result<bool, Erreur> {
    let (Some(cle), Some(signature)) = (texte(cle).and_then(|t| PublicKey::decode(&t).ok()), texte(signature).and_then(|t| Signature::decode(&t).ok())) else { return Ok(false) };
    // Le nom, donc le numéro, est dans la partie signée : une ancienne version ne se fait pas passer pour la nouvelle.
    if !signature.trusted_comment().split('\t').any(|champ| champ.strip_prefix("file:") == Some(nom)) {
        return Ok(false);
    }
    let Ok(mut controle) = cle.verify_stream(&signature) else { return Ok(false) };
    let mut lu = File::open(fichier).map_err(disque)?;
    let mut morceau = vec![0; 256 * 1024];
    loop {
        if arret.load(Ordering::Relaxed) {
            return Err(arrete());
        }
        match lu.read(&mut morceau).map_err(disque)? {
            0 => return Ok(controle.finalize().is_ok()),
            octets => controle.update(&morceau[..octets]),
        }
    }
}

fn texte(en_base64: &str) -> Option<String> {
    String::from_utf8(BASE64_STANDARD.decode(en_base64.trim()).ok()?).ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod essais {
    use super::*;

    fn cle_livree() -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../appli/cle-publique.txt")).unwrap()
    }

    /// Partie vide ou abîmée dans une version, elle empêcherait ceux qui l'ont de recevoir les suivantes.
    #[test]
    fn la_cle_livree_se_lit() {
        PublicKey::decode(&texte(&cle_livree()).unwrap()).unwrap();
    }

    /// Le même contrôle que chez l'utilisateur, avant d'envoyer : une version signée d'une autre clé ne s'installerait chez personne.
    #[test]
    #[ignore = "lancé par outils/preparer-version.sh, sur les fichiers d'une vraie version"]
    fn la_version_preparee_sera_acceptee() {
        let cle = cle_livree();
        let fichiers = std::env::var("REGIE_VERSION_PREPAREE").unwrap();
        for fichier in fichiers.lines().map(Path::new) {
            let nom = fichier.file_name().unwrap().to_str().unwrap();
            let signature = std::fs::read_to_string(fichier.with_file_name(format!("{nom}.sig"))).unwrap();
            assert!(vient_de_regie(fichier, nom, &signature, &cle, &AtomicBool::new(false)).unwrap(), "{nom} : signature refusée");
        }
    }
}
