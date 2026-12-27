use regie_langues::dit;
use super::bibliotheque::{etiquettes, lien};
use super::{nom, noms_courts, refus};
use crate::{bornes::*, Erreur, Id, Idee, Note};
use std::collections::HashSet;

pub(super) fn note(note: &Note) -> Result<(), Erreur> {
    nom(&note.phrase, dit!("La phrase"))?;
    if note.notes.chars().count() > IDEE_NOTES_CARACTERES {
        return Err(refus(&dit!("Ces notes sont trop longues : {IDEE_NOTES_CARACTERES} caractères au plus.")));
    }
    etiquettes(&note.etiquettes)?;
    lien(&note.lien)
}

pub(super) fn idees(idees: &[Id]) -> Result<(), Erreur> {
    let uniques = idees.iter().collect::<HashSet<_>>().len();
    if (1..=IDEES_MAX).contains(&uniques) && uniques == idees.len() { Ok(()) } else { Err(refus(dit!("Choisis au moins une idée."))) }
}

impl Idee {
    /// Des plafonds seulement, comme pour une fiche.
    pub fn verifier(&self) -> Result<(), Erreur> {
        let note = &self.note;
        let noms = [&note.phrase, &self.creee_le, &self.modifiee_le].into_iter().chain(&note.etiquettes);
        if noms_courts(noms) && note.etiquettes.len() <= ETIQUETTES_MAX && note.notes.chars().count() <= IDEE_NOTES_CARACTERES && note.lien.chars().count() <= LIEN_CARACTERES {
            Ok(())
        } else {
            Err(refus(dit!("Un texte de cette idée est trop long. Raccourcis-le, puis recommence.")))
        }
    }
}
