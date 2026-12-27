//! Un atelier d'avant le 26 décembre 2026 mêlait les notes de Régie à ce que l'utilisateur ouvre. Elles passent dans « Données de
//! Régie ». Rien ne se recopie ni ne s'efface : chaque dossier change de place en entier, et `atelier.json` en dernier. Tant qu'il
//! est en haut, il reste à faire : une coupure se finit à l'ouverture suivante.
//!
//! « Videos » et « Projets » restent où ils sont : ce sont des sources, et leurs vidéos y gardent leur place.
use regie_langues::dit;
use super::dossiers::{creer_les_visibles, DONNEES, PRINCIPAL};
use super::lire_fiche_atelier;
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer, pas};
use crate::erreurs::{disque, refus};
use crate::fiches::{charger, conflits_du_principal};
use crate::{bibliotheque, verrou};
use regie_formats::{CodeErreur, Element, Erreur};
use std::fs;
use std::path::Path;

const NOTES: [&str; 7] = ["fiches", "historique", "textes", "couvertures", "paroles", "idees", "bibliotheque"];

/// Vrai : il y a à convertir. Un `atelier.json` abîmé, ou celui d'un autre logiciel, se refuse avant qu'on ait touché à rien.
pub(super) fn a_convertir(lieu: &Path) -> Result<bool, Erreur> {
    if !morceau(lieu, PRINCIPAL, Sorte::Fichier)?.is_file() {
        return Ok(false);
    }
    // Il se déplace d'un seul geste : aucune coupure ne laisse les deux. C'est une sauvegarde, remise là pour servir.
    libre(&lieu.join(DONNEES), PRINCIPAL)?;
    lire_fiche_atelier(lieu).map(|_| true)
}

pub(super) fn convertir(lieu: &Path, racine: &Path) -> Result<(), Erreur> {
    if !a_convertir(lieu)? {
        return Ok(());
    }
    // Une Régie d'avant peut encore l'avoir ouvert.
    let ancien = verrou::prendre(lieu)?;
    // D'abord : une place prise arrête tout avant le premier déplacement.
    creer_les_visibles(lieu)?;
    for nom in NOTES {
        morceau(lieu, nom, Sorte::Dossier)?;
        deplacer(lieu, racine, nom)?;
    }
    for nom in conflits_du_principal(lieu)? {
        deplacer(lieu, racine, &nom)?;
    }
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
    libre(racine, nom)?;
    pas().and_then(|()| fs::rename(depart, arrivee)).map_err(disque)
}

/// Un renommage passerait par-dessus un fichier, et un dossier vide.
fn libre(racine: &Path, nom: &str) -> Result<(), Erreur> {
    if racine.join(nom).symlink_metadata().is_ok() {
        return Err(refus(CodeErreur::ChangeAilleurs, &dit!("Régie range maintenant ses notes dans « {DONNEES} », et « {nom} » y est déjà en double. Mets de côté le plus ancien des deux, puis recommence.")));
    }
    Ok(())
}
