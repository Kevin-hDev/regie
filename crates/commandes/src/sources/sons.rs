//! Les sons vus en lisant les dossiers. Rien n'en est écrit : la lecture suivante les retrouve.
use super::releve::{Fichier, Releve};
use crate::etat::Etat;
use crate::reconnaitre::sans_les_produits;
use regie_formats::bornes::{IGNORES_MAX, SONS_TROUVES_MAX};
use regie_formats::{Erreur, Evenement, Genre, Id, Source};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// Ceux d'une source, dans l'ordre des chemins.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Lus {
    pub fichiers: Vec<Fichier>,
    /// Il y en avait plus que la place qui restait.
    pub tronque: bool,
}

/// Une source absente d'ici n'a pas encore été lue.
#[derive(Default)]
pub(crate) struct Sons(BTreeMap<Id, Lus>);

impl Sons {
    pub(crate) fn de(&self, source: &Id) -> Option<&Lus> {
        self.0.get(source)
    }

    pub(crate) fn contient(&self, source: &Id, chemin: &str) -> bool {
        self.de(source).is_some_and(|lus| lus.fichiers.iter().any(|f| f.chemin == chemin))
    }

    /// Remplace ce qu'on savait des sources lues, oublie celles qui ne sont plus suivies. Les premières de `suivies` ont la place d'abord.
    /// Rend vrai si quelque chose a changé.
    fn retenir(&mut self, suivies: &[Source], lues: Vec<(Id, Vec<Fichier>)>) -> bool {
        let avant = self.0.clone();
        self.0.extend(lues.into_iter().map(|(source, fichiers)| (source, Lus { fichiers, tronque: false })));
        self.0.retain(|id, _| suivies.iter().any(|s| s.id == *id));
        // Un son retiré reste connu, pour que l'annulation le ramène, mais ne prend la place d'aucun autre.
        let mut place = SONS_TROUVES_MAX;
        for source in suivies {
            let Some(lus) = self.0.get_mut(&source.id) else { continue };
            let retires: HashSet<&str> = source.sons_retires.iter().map(String::as_str).collect();
            let mut manque = false;
            lus.fichiers.retain(|f| {
                if retires.contains(f.chemin.as_str()) {
                    return true;
                }
                manque |= place == 0;
                let gardee = place > 0;
                place -= usize::from(gardee);
                gardee
            });
            lus.tronque |= manque;
        }
        self.0 != avant
    }
}

/// Un de plus que la place, pour savoir s'il en manque.
pub(super) fn du_releve(releve: &Releve) -> Vec<Fichier> {
    let sons: Vec<&Fichier> = releve.fichiers.iter().filter(|f| f.genre == Genre::Son).collect();
    sans_les_produits(&sons).into_iter().take(SONS_TROUVES_MAX + IGNORES_MAX + 1).cloned().collect()
}

/// Les dossiers de sons d'abord : l'utilisateur les a donnés pour leurs sons, ceux d'un dossier de vidéos viennent en plus.
fn suivies(etat: &mut Etat, donnees: &Path) -> Result<Vec<Source>, Erreur> {
    let mut sources = etat.atelier(donnees)?.fiche.sources.clone();
    sources.sort_by_key(|s| !s.de_sons());
    Ok(sources)
}

/// Suivies, et pas encore lues.
pub(super) fn a_lire(etat: &mut Etat, donnees: &Path) -> Result<Vec<Id>, Erreur> {
    let suivies = suivies(etat, donnees)?;
    Ok(suivies.into_iter().map(|s| s.id).filter(|id| etat.sons.de(id).is_none()).collect())
}

/// Ce qui n'a pas pu se lire passe pour vide : resté à lire, chaque action relancerait la lecture.
pub(super) fn renoncer(etat: &mut Etat, donnees: &Path) -> Result<(), Erreur> {
    let vides = a_lire(etat, donnees)?.into_iter().map(|id| (id, Vec::new())).collect();
    noter(etat, donnees, vides)
}

pub(super) fn noter(etat: &mut Etat, donnees: &Path, lues: Vec<(Id, Vec<Fichier>)>) -> Result<(), Erreur> {
    let suivies = suivies(etat, donnees)?;
    if etat.sons.retenir(&suivies, lues) {
        etat.annonces.extend([Evenement::Bibliotheque, Evenement::Atelier]);
    }
    Ok(())
}
