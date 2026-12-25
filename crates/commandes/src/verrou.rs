//! Un vrai verrou du système : libéré tout seul si l'appli meurt.
use crate::erreurs::{disque, refus};
use regie_formats::{CodeErreur, Erreur};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

/// L'atelier est à nous tant que cette valeur existe.
pub(crate) struct Verrou(File);

impl Drop for Verrou {
    /// Fermer le fichier ne suffit pas : un programme en train de démarrer en a, un court instant, une copie ouverte.
    fn drop(&mut self) {
        if let Err(panne) = self.0.unlock() {
            eprintln!("verrou de l'atelier non rendu : {:?}", panne.kind());
        }
    }
}

pub(crate) fn prendre(atelier: &Path) -> Result<Verrou, Erreur> {
    let fichier = OpenOptions::new().create(true).truncate(false).write(true).open(atelier.join(".verrou")).map_err(disque)?;
    match fichier.try_lock() {
        Ok(()) => Ok(Verrou(fichier)),
        Err(TryLockError::WouldBlock) => Err(refus(CodeErreur::Occupe, "Cet atelier est déjà ouvert dans une autre fenêtre de Régie. Ferme-la, puis réessaie.")),
        Err(TryLockError::Error(panne)) => Err(disque(panne)),
    }
}
