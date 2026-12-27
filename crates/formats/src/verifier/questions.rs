use regie_langues::dit;
use super::refus;
use crate::{bornes::*, Erreur, Id, Question};
use std::collections::HashSet;

fn plein(texte: &str, max: usize) -> bool {
    !texte.trim().is_empty() && texte.chars().count() <= max
}

pub(super) fn poser(texte: &str, choix: &[String]) -> Result<(), Erreur> {
    if !plein(texte, QUESTION_CARACTERES) {
        return Err(refus(&dit!("Une question a de 1 à {QUESTION_CARACTERES} caractères.")));
    }
    let uniques = choix.iter().collect::<HashSet<_>>().len();
    if choix.len() > QUESTION_CHOIX_MAX || uniques < choix.len() || !choix.iter().all(|c| plein(c, QUESTION_CHOIX_CARACTERES)) {
        return Err(refus(&dit!("Propose au plus {QUESTION_CHOIX_MAX} réponses différentes, de {QUESTION_CHOIX_CARACTERES} caractères au plus.")));
    }
    Ok(())
}

pub(super) fn repondre(reponse: &str) -> Result<(), Erreur> {
    if plein(reponse, QUESTION_CARACTERES) { Ok(()) } else { Err(refus(&dit!("Une réponse a de 1 à {QUESTION_CARACTERES} caractères."))) }
}

pub(super) fn questions(questions: &[Id]) -> Result<(), Erreur> {
    let uniques = questions.iter().collect::<HashSet<_>>().len();
    if (1..=QUESTIONS_MAX).contains(&uniques) && uniques == questions.len() { Ok(()) } else { Err(refus(dit!("Choisis au moins une question."))) }
}

impl Question {
    /// Des plafonds seulement, comme pour une fiche.
    pub fn verifier(&self) -> Result<(), Erreur> {
        let court = |texte: &String, max: usize| texte.chars().count() <= max;
        let dates = [&self.creee_le, &self.modifiee_le];
        if court(&self.texte, QUESTION_CARACTERES) && court(&self.reponse, QUESTION_CARACTERES) && self.choix.len() <= QUESTION_CHOIX_MAX && self.choix.iter().all(|c| court(c, QUESTION_CHOIX_CARACTERES)) && dates.iter().all(|d| court(d, NOM_CARACTERES)) {
            Ok(())
        } else {
            Err(refus(dit!("Un texte de cette question est trop long. Raccourcis-le, puis recommence.")))
        }
    }
}
