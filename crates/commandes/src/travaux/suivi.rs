//! Ce qu'un travail voit de lui-même : s'il doit s'arrêter, et où dire qu'il avance.
use super::Travaux;
use crate::journal::Ligne;
use crate::programmes::arrete;
use regie_formats::{CopieExport, Erreur, EtatTravail, Evenement, Id};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const ENTRE_DEUX: Duration = Duration::from_millis(250);

pub(crate) struct Suivi<'t> {
    travaux: &'t Travaux,
    id: &'t Id,
    pub arret: &'t AtomicBool,
}

impl<'t> Suivi<'t> {
    pub(super) fn new(travaux: &'t Travaux, id: &'t Id, arret: &'t AtomicBool) -> Self {
        Self { travaux, id, arret }
    }

    pub(crate) fn id(&self) -> &Id {
        self.id
    }

    /// Ce que le travail a fait, sous son identifiant : ni chemin, ni titre.
    pub(crate) fn noter(&self, evenement: &str, detail: String) {
        self.travaux.journal.noter(Ligne { op: self.id, evenement, action: None, detail: Some(detail) });
    }

    pub(crate) fn continuer(&self) -> Result<(), Erreur> {
        if self.arret.load(Ordering::Relaxed) { Err(arrete()) } else { Ok(()) }
    }

    /// Ce que dira le travail fini de la copie d'un export.
    pub(crate) fn copie(&self, copie: CopieExport) {
        if let Some(place) = self.travaux.registre().place(self.id) {
            place.travail.copie = Some(copie);
        }
    }

    /// `part` de 0 à 1. Annoncée quatre fois par seconde au plus, et jamais en recul.
    pub(crate) fn avancer(&self, part: f64) {
        let travail = {
            let mut registre = self.travaux.registre();
            let Some(place) = registre.place(self.id) else { return };
            let EtatTravail::EnCours { part: avant } = &mut place.travail.etat else { return };
            *avant = if part.is_finite() { part.clamp(*avant, 1.0) } else { *avant };
            if place.dit.is_some_and(|dit| dit.elapsed() < ENTRE_DEUX) {
                return;
            }
            place.dit = Some(Instant::now());
            place.travail.clone()
        };
        self.travaux.annonces.dire(Evenement::Travail { travail });
    }
}
