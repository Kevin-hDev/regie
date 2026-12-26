//! Un atelier d'avant le 26 décembre 2026 mêlait les notes de Régie à ce que l'utilisateur ouvre. Elles passent dans « Données de
//! Régie ». Rien ne se recopie ni ne s'efface : chaque dossier change de place en entier, et `atelier.json` en dernier. Tant qu'il
//! est en haut, il reste à faire : une coupure se finit à l'ouverture suivante.
//!
//! « Videos » et « Projets » restent où ils sont : ce sont des sources, et leurs vidéos y gardent leur place.
use super::dossiers::{creer_les_visibles, PRINCIPAL};
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer, pas};
use crate::erreurs::{disque, refus};
use crate::fiches::{charger, conflits_du_principal};
use crate::{bibliotheque, verrou};
use regie_formats::{CodeErreur, Element, Erreur};
use std::fs;
use std::path::Path;

const NOTES: [&str; 7] = ["fiches", "historique", "textes", "couvertures", "paroles", "idees", "bibliotheque"];

pub(super) fn convertir(lieu: &Path, racine: &Path) -> Result<(), Erreur> {
    if !morceau(lieu, PRINCIPAL, Sorte::Fichier)?.is_file() || racine.join(PRINCIPAL).is_file() {
        return Ok(());
    }
    // Une Régie d'avant peut encore l'avoir ouvert.
    let ancien = verrou::prendre(lieu)?;
    for nom in NOTES {
        morceau(lieu, nom, Sorte::Dossier)?;
        deplacer(lieu, racine, nom)?;
    }
    for nom in conflits_du_principal(lieu)? {
        deplacer(lieu, racine, &nom)?;
    }
    creer_les_visibles(lieu)?;
    for element in charger::<Element>(racine)?.par_id.values() {
        bibliotheque::sortir(racine, element)?;
    }
    deplacer(lieu, racine, PRINCIPAL)?;
    drop(ancien);
    effacer(&lieu.join(verrou::NOM)).map_err(disque)
}

fn deplacer(lieu: &Path, racine: &Path, nom: &str) -> Result<(), Erreur> {
    let (depart, arrivee) = (lieu.join(nom), racine.join(nom));
    if depart.symlink_metadata().is_err() {
        return Ok(());
    }
    // Un renommage passerait par-dessus un fichier, et un dossier vide.
    if arrivee.symlink_metadata().is_ok() {
        return Err(refus(CodeErreur::ChangeAilleurs, &format!("Régie range maintenant ses notes dans « {} », et « {nom} » y est déjà en double. Mets de côté le plus ancien des deux, puis recommence.", super::DONNEES)));
    }
    pas().and_then(|()| fs::rename(depart, arrivee)).map_err(disque)
}
