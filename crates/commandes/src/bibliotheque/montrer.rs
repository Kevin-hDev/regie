//! Le chemin réel d'un fichier de la bibliothèque, pour le montrer dans son dossier ou le glisser dehors.
use regie_langues::dit;
use super::{connu, fichiers};
use crate::erreurs::{fichier_introuvable, refus};
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, Id};
use std::path::PathBuf;

pub(crate) fn montrable(regie: &Regie, element: &Id, preuve: Option<&Id>) -> Result<PathBuf, Erreur> {
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    let element = connu(atelier, element)?;
    let place = match preuve {
        None => fichiers::fichier(&atelier.racine, element)?,
        Some(id) => {
            let preuve = element.preuves.iter().find(|p| p.id == *id).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cette preuve n'est plus là.")))?;
            fichiers::preuve(&atelier.racine, &element.id, preuve)?
        }
    };
    dunce::canonicalize(place).ok().filter(|p| p.is_file()).ok_or_else(fichier_introuvable)
}
