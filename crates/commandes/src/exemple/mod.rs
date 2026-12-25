//! L'exemple : un petit atelier fabriqué, à part, pour essayer sans ses propres vidéos. `reglages.exemple` dit seul si on y est.
mod calendrier;
mod collection;
mod contenu;
mod depart;
mod effacer;
mod fabriquer;
mod place;

pub(crate) use place::Place;

use crate::atelier;
use crate::demarrage::{demarrage, vue};
use crate::etat::Etat;
use crate::horloge::nouvel_id;
use crate::journal::{Journal, Ligne};
use crate::reglages::ecrire_reglages;
use crate::{Regie, FERMETURE_MAX};
use effacer::{effacer, place_prise, Issue};
use place::Trouve;
use regie_formats::{AtelierVu, Demarrage, Erreur, Evenement, Id, ReglagesOrdinateur};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

fn noter(journal: &Journal, evenement: &str, detail: Option<String>) {
    journal.noter(Ligne { op: &nouvel_id(), evenement, action: None, detail });
}

/// Un effacement raté n'empêche rien : il se retente au démarrage suivant.
fn nettoyer(place: &Place, journal: &Journal) {
    match effacer(place) {
        Ok(Issue::Efface) => {}
        Ok(Issue::FichiersGardes) => noter(journal, "exemple_fichiers_gardes", None),
        Err(e) => noter(journal, "exemple_non_efface", Some(format!("{:?} {:?}", e.code, crate::erreurs::detail()))),
    }
}

/// Au démarrage : on reste dans un exemple entier ; de tout autre, il ne reste rien.
pub(crate) fn reprendre(donnees: &Path, reglages: &mut ReglagesOrdinateur, journal: &Journal) {
    let place = Place::dans(donnees);
    if reglages.exemple.is_some() && place.entiere() {
        return;
    }
    // Sans l'écrire : relu tel quel, le fichier mène au même endroit, et un disque plein n'empêche pas d'ouvrir Régie.
    reglages.exemple = None;
    nettoyer(&place, journal);
}

/// Effacé ou abîmé à la main pendant qu'on y était, on n'y est plus : personne ne doit l'ouvrir pendant qu'il se refait.
pub(crate) fn y_est(etat: &mut Etat, donnees: &Path) -> bool {
    if etat.reglages.exemple.is_some() && !Place::dans(donnees).entiere() {
        etat.reglages.exemple = None;
        etat.atelier = None;
    }
    etat.reglages.exemple.is_some()
}

/// Les deux annonces : l'atelier, et toutes ses vidéos.
fn basculer(etat: &mut Etat, donnees: &Path, exemple: Option<BTreeMap<Id, String>>) -> Result<(), Erreur> {
    let reglages = ReglagesOrdinateur { exemple, ..etat.reglages.clone() };
    ecrire_reglages(donnees, &reglages)?;
    etat.reglages = reglages;
    etat.atelier = None;
    etat.annonces.extend([Evenement::Atelier, Evenement::Videos { videos: None }]);
    Ok(())
}

pub(crate) fn essayer(regie: &Regie) -> Result<AtelierVu, Erreur> {
    let _tour = regie.exemple.lock().unwrap_or_else(|e| e.into_inner());
    let donnees = &regie.lieux.donnees;
    let place = Place::dans(donnees);
    {
        let etat = &mut *regie.etat()?;
        if y_est(etat, donnees) {
            return vue(etat, donnees);
        }
    }
    if matches!(place.regarder()?, Trouve::Autre) {
        return Err(place_prise());
    }
    // Abîmé à la main, l'exemple est encore noté sur le disque : coupé pendant qu'il se refait, on y rouvrirait à moitié.
    ecrire_reglages(donnees, &regie.etat()?.reglages)?;
    effacer(&place)?;
    let sources = fabriquer::fabriquer(&place, &regie.version_appli).inspect_err(|_| nettoyer(&place, &regie.journal))?;
    let etat = &mut *regie.etat()?;
    // Ouvert avant de lâcher l'atelier d'avant : un échec laisse l'utilisateur où il était.
    let nouveau = atelier::ouvrir(&place.atelier, &place.ordinateur)?;
    basculer(etat, donnees, Some(sources))?;
    etat.atelier = Some(nouveau);
    vue(etat, donnees)
}

pub(crate) fn quitter(regie: &Regie) -> Result<Demarrage, Erreur> {
    let _tour = regie.exemple.lock().unwrap_or_else(|e| e.into_inner());
    let donnees = &regie.lieux.donnees;
    let dedans = {
        let etat = &mut *regie.etat()?;
        let dedans = etat.reglages.exemple.is_some();
        if dedans {
            basculer(etat, donnees, None)?;
        }
        dedans
    };
    if dedans {
        // ponytail: arrête tout, même un travail que l'atelier retrouvé vient de lancer ; il repart au prochain affichage.
        if !regie.travaux.tout_arreter(Instant::now() + FERMETURE_MAX) {
            noter(&regie.journal, "travaux_abandonnes", None);
        }
        regie.medias.oublier_les_adresses();
        regie.medias.reprendre();
        nettoyer(&Place::dans(donnees), &regie.journal);
    }
    demarrage(&mut *regie.etat()?, &regie.lieux, &regie.version_appli)
}
