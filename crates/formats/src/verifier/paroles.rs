use regie_langues::dit;
use super::finition::entre;
use super::{noms_courts, refus};
use crate::{bornes::*, Erreur, Paroles};

/// Une phrase vidée s'en va : un texte vide est permis.
pub(super) fn correction(avant: &str, texte: &str) -> Result<(), Erreur> {
    if [avant, texte].iter().any(|t| t.chars().count() > PHRASE_CARACTERES) {
        return Err(refus(&dit!("Cette phrase est trop longue : {PHRASE_CARACTERES} caractères au plus.")));
    }
    Ok(())
}

impl Paroles {
    pub fn verifier(&self) -> Result<(), Erreur> {
        let instants = self.phrases.iter().flat_map(|p| [p.debut_s, p.fin_s].into_iter().chain(p.mots.iter().flat_map(|m| [m.debut_s, m.fin_s])));
        let phrases = self.phrases.iter().all(|p| p.mots.iter().map(|m| m.texte.chars().count() + 1).sum::<usize>() <= PHRASE_CARACTERES + 1);
        let noms = [&self.modele, &self.ecoutees_le, &self.repere.bouts].into_iter();
        if self.phrases.len() <= PHRASES_MAX && phrases && noms_courts(noms) && instants.into_iter().all(|s| entre(s, 0.0, INSTANT_MAX_S)) {
            Ok(())
        } else {
            Err(refus(dit!("Il y a trop de paroles dans cette vidéo pour les garder.")))
        }
    }
}
