//! La file des travaux : qui attend, qui tourne, qui a fini. Un seul à la fois par genre, et deux genres peuvent partager une file.
use regie_langues::dit;
use super::ferme;
use crate::auteur::{auteur, lot, Lot};
use crate::erreurs::refus;
use crate::horloge::nouvel_id;
use regie_formats::{Auteur, CodeErreur, Erreur, EtatTravail, GenreTravail, Id, Travail};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

const FINIS_MAX: usize = 100;
const EN_ROUTE_MAX: usize = 100;

pub(super) struct Place {
    pub travail: Travail,
    pub arret: Arc<AtomicBool>,
    pub par: Auteur,
    /// Celui dont l'annulation l'arrête.
    lot: Option<Lot>,
    /// Quand sa progression a été annoncée.
    pub dit: Option<Instant>,
    cle: Option<String>,
    /// Ni derrière les autres de son genre, ni devant eux.
    a_part: bool,
}

#[derive(Default)]
pub(super) struct Registre {
    pub ferme: bool,
    /// Inscrits et pas encore finis : ceux que la fermeture attend.
    pub vivants: usize,
    /// Finis, mais pas encore écrits au journal : la fermeture les attend aussi, sinon leur ligne se perd.
    pub a_dire: usize,
    /// Dans l'ordre d'arrivée.
    pub places: VecDeque<Place>,
}

/// L'écoute et les sous-titres du montage lancent le même programme, sur les mêmes fichiers de passage.
fn meme_file(un: GenreTravail, autre: GenreTravail) -> bool {
    let file = |genre| if genre == GenreTravail::SousTitres { GenreTravail::Ecoute } else { genre };
    file(un) == file(autre)
}

fn en_route(travail: &Travail) -> bool {
    matches!(travail.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. })
}

impl Registre {
    /// Celui qu'on vient d'arrêter ne compte plus : le redemander en lance un autre.
    pub(super) fn en_route(&self, cle: &str) -> Option<Travail> {
        self.places.iter().find(|p| p.cle.as_deref() == Some(cle) && en_route(&p.travail) && !p.arret.load(Ordering::Relaxed)).map(|p| p.travail.clone())
    }

    /// Refuse s'il n'y a pas la place pour `nombre` travaux de plus.
    pub(super) fn verifier(&self, nombre: usize) -> Result<(), Erreur> {
        if self.ferme {
            return Err(ferme());
        }
        if self.vivants + nombre > EN_ROUTE_MAX {
            return Err(refus(CodeErreur::Plein, dit!("Trop de travaux attendent déjà. Laisse-les finir, puis recommence.")));
        }
        Ok(())
    }

    pub(super) fn inscrire(&mut self, genre: GenreTravail, video: Option<Id>, cle: Option<String>, a_part: bool) -> Result<(Travail, Arc<AtomicBool>), Erreur> {
        self.verifier(1)?;
        let travail = Travail { id: nouvel_id(), genre, video, etat: EtatTravail::EnAttente, copie: None };
        let arret = Arc::new(AtomicBool::new(false));
        self.places.push_back(Place { travail: travail.clone(), arret: Arc::clone(&arret), par: auteur(), lot: lot(), dit: None, cle, a_part });
        self.vivants += 1;
        Ok((travail, arret))
    }

    /// `None` s'il n'avait rien en route.
    pub(super) fn arreter_lot(&self, lot: &Id) -> Option<Lot> {
        let siens = self.places.iter().filter(|p| en_route(&p.travail) && p.lot.as_ref().is_some_and(|l| l.id == *lot));
        let mut arrete = None;
        for place in siens {
            place.arret.store(true, Ordering::Relaxed);
            arrete.clone_from(&place.lot);
        }
        arrete
    }

    pub(super) fn place(&mut self, id: &Id) -> Option<&mut Place> {
        self.places.iter_mut().find(|p| p.travail.id == *id)
    }

    /// Son tour est venu s'il est le premier en route de sa file.
    pub(super) fn commencer(&mut self, id: &Id) -> Option<Travail> {
        let (genre, a_part) = self.place(id).map(|p| (p.travail.genre, p.a_part))?;
        let devant = |p: &&mut Place| !a_part && !p.a_part && meme_file(p.travail.genre, genre) && en_route(&p.travail);
        let place = self.places.iter_mut().find(|p| p.travail.id == *id || devant(p)).filter(|p| p.travail.id == *id)?;
        place.travail.etat = EtatTravail::EnCours { part: 0.0 };
        Some(place.travail.clone())
    }

    /// `None` s'il était déjà fini.
    pub(super) fn finir(&mut self, id: &Id, etat: EtatTravail) -> Option<Travail> {
        let place = self.place(id).filter(|p| en_route(&p.travail))?;
        place.travail.etat = etat;
        let travail = place.travail.clone();
        self.vivants -= 1;
        let finis = self.places.len() - self.vivants;
        if finis > FINIS_MAX {
            if let Some(plus_ancien) = self.places.iter().position(|p| !en_route(&p.travail)) {
                self.places.remove(plus_ancien);
            }
        }
        Some(travail)
    }
}
