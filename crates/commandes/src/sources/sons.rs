//! Les sons vus en lisant les dossiers. Rien n'en est écrit : la lecture suivante les retrouve.
use super::releve::{Fichier, Releve};
use crate::etat::Etat;
use crate::reconnaitre::sans_les_produits;
use regie_formats::bornes::SONS_TROUVES_MAX;
use regie_formats::{Erreur, Evenement, Genre, Id};
use std::collections::BTreeMap;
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
    fn retenir(&mut self, suivies: &[Id], lues: Vec<(Id, Vec<Fichier>)>) -> bool {
        let avant = self.0.clone();
        self.0.extend(lues.into_iter().map(|(source, fichiers)| (source, Lus { fichiers, tronque: false })));
        self.0.retain(|id, _| suivies.contains(id));
        let mut place = SONS_TROUVES_MAX;
        for id in suivies {
            let Some(lus) = self.0.get_mut(id) else { continue };
            lus.tronque |= lus.fichiers.len() > place;
            lus.fichiers.truncate(place);
            place -= lus.fichiers.len();
        }
        self.0 != avant
    }
}

/// Un de plus que la place, pour savoir s'il en manque.
pub(super) fn du_releve(releve: &Releve) -> Vec<Fichier> {
    let sons: Vec<&Fichier> = releve.fichiers.iter().filter(|f| f.genre == Genre::Son).collect();
    sans_les_produits(&sons).into_iter().take(SONS_TROUVES_MAX + 1).cloned().collect()
}

/// Les dossiers de sons d'abord : l'utilisateur les a donnés pour leurs sons, ceux d'un dossier de vidéos viennent en plus.
fn suivies(etat: &mut Etat, donnees: &Path) -> Result<Vec<Id>, Erreur> {
    let mut sources: Vec<_> = etat.atelier(donnees)?.fiche.sources.iter().collect();
    sources.sort_by_key(|s| !s.de_sons());
    Ok(sources.into_iter().map(|s| s.id.clone()).collect())
}

/// Suivies, et pas encore lues.
pub(super) fn a_lire(etat: &mut Etat, donnees: &Path) -> Result<Vec<Id>, Erreur> {
    let mut suivies = suivies(etat, donnees)?;
    suivies.retain(|id| etat.sons.de(id).is_none());
    Ok(suivies)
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
