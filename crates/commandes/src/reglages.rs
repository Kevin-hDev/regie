//! `reglages.json` : ce qui ne vaut que pour cet ordinateur.
use crate::chemins::lire_borne;
use crate::ecriture::ecrire;
use crate::erreurs::{disque, trop_recent};
use regie_formats::bornes::FICHE_OCTETS;
use regie_formats::{Erreur, ReglagesOrdinateur, VERSION_REGLAGES};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) const NOM: &str = "reglages.json";

/// Le second élément dit qu'un fichier illisible a été mis de côté.
pub(crate) fn lire(donnees: &Path) -> Result<(ReglagesOrdinateur, bool), Erreur> {
    let octets = match lire_borne(&donnees.join(NOM), FICHE_OCTETS) {
        Ok(octets) => octets,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok((ReglagesOrdinateur::default(), false)),
        // Trop gros, ou pas un fichier : illisible aussi. Vide n'est pas du JSON, il part de côté.
        Err(panne) if matches!(panne.kind(), ErrorKind::FileTooLarge | ErrorKind::InvalidInput) => Vec::new(),
        Err(panne) => return Err(disque(panne)),
    };
    match serde_json::from_slice(&octets) {
        Ok(reglages) => Ok((reglages, false)),
        Err(_) => {
            fs::rename(donnees.join(NOM), donnees.join("reglages.illisible.json")).map_err(disque)?;
            Ok((ReglagesOrdinateur::default(), true))
        }
    }
}

pub(crate) fn ecrire_reglages(donnees: &Path, reglages: &ReglagesOrdinateur) -> Result<(), Erreur> {
    if reglages.version > VERSION_REGLAGES {
        return Err(trop_recent());
    }
    let octets = serde_json::to_vec_pretty(reglages).map_err(|e| disque(e.into()))?;
    ecrire(&donnees.join(NOM), &octets).map_err(disque)
}
