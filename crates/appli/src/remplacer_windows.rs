//! Sous Windows : c'est l'installateur de Régie qui la remplace, une fois qu'elle est fermée.
use crate::{Depart, AU_DEMARRAGE};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn fichier(numero: &str) -> String {
    format!("Regie_{numero}_windows_x64-setup.exe")
}

/// Ce programme, une fois installé : lui seul a son programme de désinstallation à côté de lui.
pub(crate) fn programme() -> Option<PathBuf> {
    std::env::current_exe().ok().filter(|programme| programme.with_file_name("uninstall.exe").is_file())
}

pub(crate) fn possible() -> bool {
    programme().is_some()
}

/// `/P` : une petite barre d'avancement, sans rien à cliquer. `/S` : rien du tout. `/R` : Régie rouverte, si tout s'est bien passé, avec `/ARGS`.
pub(crate) fn installer(fichier: &Path, _numero: &str, rouvrir: Option<Depart>) -> io::Result<Option<Command>> {
    let mut commande = Command::new(fichier);
    commande.args(match rouvrir {
        Some(Depart::Ordinateur) => ["/S", "/R", "/UPDATE", "/ARGS", AU_DEMARRAGE].as_slice(),
        Some(_) => &["/P", "/R", "/UPDATE"],
        None => &["/S", "/UPDATE"],
    });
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
