//! Ce qui a été demandé à la boîte à outils depuis l'ouverture. Le registre des travaux oublie les anciens : ceci s'en souvient.
use regie_formats::bornes::TRANSFORMATIONS_MAX;
use regie_formats::{Cible, EtatTravail, GenreTravail, Id, Outil, Ouvrage, Transformation, Travail};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

pub(super) struct Entree {
    pub travail: Id,
    pub fichier: Cible,
    pub nom: String,
    pub octets: u64,
    pub outil: Outil,
    pub fin: Option<Fin>,
}

pub(super) struct Fin {
    pub etat: EtatTravail,
    pub ouvrage: Option<(Ouvrage, PathBuf)>,
}

#[derive(Default)]
pub(crate) struct Outils(Mutex<VecDeque<Entree>>);

fn en_route(travaux: &[Travail], id: &Id) -> bool {
    travaux.iter().any(|t| t.id == *id && matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. }))
}

impl Outils {
    fn entrees(&self) -> MutexGuard<'_, VecDeque<Entree>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// La plus récente en tête ; un travail déjà noté ne l'est pas deux fois. Les plus anciennes finies partent d'abord.
    pub(super) fn noter(&self, entree: Entree, travaux: &[Travail]) {
        let mut entrees = self.entrees();
        if entrees.iter().any(|e| e.travail == entree.travail) {
            return;
        }
        entrees.push_front(entree);
        while entrees.len() > TRANSFORMATIONS_MAX {
            // Le registre des travaux borne ceux qui tournent sous ce nombre : il y en a toujours une de finie.
            let Some(rang) = entrees.iter().rposition(|e| e.fin.is_some() || !en_route(travaux, &e.travail)) else { break };
            entrees.remove(rang);
        }
    }

    pub(super) fn finir(&self, travail: &Id, fin: Fin) {
        if let Some(entree) = self.entrees().iter_mut().find(|e| e.travail == *travail) {
            entree.fin = Some(fin);
        }
    }

    pub(super) fn lister(&self, travaux: &[Travail]) -> Vec<Transformation> {
        let dire = |e: &Entree| {
            let etat = travaux.iter().find(|t| t.id == e.travail).map(|t| t.etat.clone());
            let etat = etat.or_else(|| e.fin.as_ref().map(|f| f.etat.clone())).unwrap_or(EtatTravail::Arrete);
            let travail = Travail { id: e.travail.clone(), genre: GenreTravail::Transformation, video: None, etat, copie: None };
            let ouvrage = e.fin.as_ref().and_then(|f| f.ouvrage.as_ref()).map(|(o, _)| o.clone());
            Transformation { travail, fichier: e.fichier.clone(), nom: e.nom.clone(), octets: e.octets, outil: e.outil, ouvrage }
        };
        self.entrees().iter().map(dire).collect()
    }

    pub(crate) fn ouvrage(&self, travail: &Id) -> Option<PathBuf> {
        let entrees = self.entrees();
        let fin = entrees.iter().find(|e| e.travail == *travail)?.fin.as_ref()?;
        fin.ouvrage.as_ref().map(|(_, chemin)| chemin.clone())
    }
}
