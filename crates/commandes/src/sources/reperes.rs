//! Les repères lus pendant une relecture. Lus une fois, hors du verrou de l'état ; redonnés de mémoire ensuite.
use super::releve::{chemin_reel, Fichier, Trace};
use crate::reperes::{inconnu, repere};
use regie_formats::Repere;
use std::collections::HashMap;
use std::path::PathBuf;

pub(crate) struct Reperes {
    racine: PathBuf,
    lus: HashMap<String, Option<Repere>>,
    pub sur_disque: bool,
}

impl Reperes {
    pub(crate) fn new(racine: PathBuf) -> Self {
        Self { racine, lus: HashMap::new(), sur_disque: true }
    }

    /// `None` : rangé en ligne, peut-être encore en train de s'écrire, ou illisible. Il sera pris à une prochaine relecture.
    pub(crate) fn de(&mut self, fichier: &Fichier) -> Option<Repere> {
        if fichier.nuage || (Trace { octets: fichier.octets, modifie: fichier.modifie }).fraiche() {
            return None;
        }
        if let Some(lu) = self.lus.get(&fichier.chemin) {
            return lu.clone();
        }
        if !self.sur_disque {
            return None;
        }
        let lu = repere(&chemin_reel(&self.racine, fichier)).ok().filter(|r| r.octets == fichier.octets);
        self.lus.insert(fichier.chemin.clone(), lu.clone());
        lu
    }

    pub(crate) fn ou_inconnu(&mut self, fichier: &Fichier) -> Repere {
        self.de(fichier).unwrap_or_else(|| inconnu(fichier.octets))
    }
}
