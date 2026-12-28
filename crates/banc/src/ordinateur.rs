//! Un ordinateur en mémoire : aucun essai n'inscrit Régie au démarrage du vrai, ni n'y pose une question.
use regie_commandes::Ordinateur;
use regie_formats::{Autorisation, Erreur};
use std::sync::{Mutex, PoisonError};

pub struct EnMemoire(Mutex<(bool, Autorisation)>);

impl Default for EnMemoire {
    fn default() -> Self {
        Self(Mutex::new((false, Autorisation::ADemander)))
    }
}

impl EnMemoire {
    fn lu<T>(&self, faire: impl FnOnce(&mut (bool, Autorisation)) -> T) -> T {
        faire(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Ordinateur for EnMemoire {
    fn au_demarrage(&self) -> Result<bool, Erreur> {
        Ok(self.lu(|etat| etat.0))
    }

    fn changer_au_demarrage(&self, oui: bool) -> Result<(), Erreur> {
        self.lu(|etat| etat.0 = oui);
        Ok(())
    }

    fn notifications(&self) -> Autorisation {
        self.lu(|etat| etat.1)
    }

    fn demander_notifications(&self) -> Result<(), Erreur> {
        self.lu(|etat| etat.1 = Autorisation::Permises);
        Ok(())
    }

    fn decalage_s(&self) -> i32 {
        0
    }
}
