//! Un vrai verrou du système : libéré tout seul si l'appli meurt.
use crate::erreurs::{disque, refus};
use regie_formats::{CodeErreur, Erreur};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

/// Le verrou tient tant que le fichier rendu reste ouvert.
pub(crate) fn prendre(atelier: &Path) -> Result<File, Erreur> {
    let fichier = OpenOptions::new().create(true).truncate(false).write(true).open(atelier.join(".verrou")).map_err(disque)?;
    match fichier.try_lock() {
        Ok(()) => Ok(fichier),
        Err(TryLockError::WouldBlock) => Err(refus(CodeErreur::Occupe, "Cet atelier est déjà ouvert dans une autre fenêtre de Régie. Ferme-la, puis réessaie.")),
        Err(TryLockError::Error(panne)) => Err(disque(panne)),
    }
}
