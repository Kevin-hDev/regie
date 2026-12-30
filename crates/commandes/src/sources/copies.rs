//! Les copies d'export posées dans un projet suivi : la relecture ne les voit pas. Elles sont notées dans `copies.json`, à part
//! d'`atelier.json` : l'annulation compare celui-ci en entier, et une note de plus empêcherait d'annuler ce qui l'a précédée.
use super::releve::{relatif, Releve};
use crate::atelier::Atelier;
use crate::chemins::lire_morceau;
use crate::ecriture::ecrire;
use crate::erreurs::{disque, trop_recent};
use crate::etat::Sources;
use crate::reconnaitre::compose;
use regie_formats::bornes::{ATELIER_OCTETS, IGNORES_MAX};
use regie_formats::{Erreur, Id};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

const FICHIER: &str = "copies.json";
const VERSION: u32 = 1;

#[derive(Default, Serialize, Deserialize)]
struct Copies {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    copies: Vec<Copie>,
}

#[derive(PartialEq, Serialize, Deserialize)]
struct Copie {
    source: Id,
    /// Relatif à la source : il vaut sur un autre ordinateur.
    chemin: String,
}

/// Illisible, il passe pour vide : au pire une copie paraît comme une vidéo, qui se retire.
fn lire(atelier: &Path) -> Copies {
    let octets = lire_morceau(atelier, FICHIER, ATELIER_OCTETS).ok().flatten();
    octets.and_then(|octets| serde_json::from_slice(&octets).ok()).unwrap_or_default()
}

/// Avant que les fichiers prennent leur place : une coupure ne laisse pas une copie que rien n'écarte.
/// Chaque projet qui les contient les note, un projet rangé dans un autre compris.
pub(crate) fn noter(atelier: &Atelier, sources: &Sources, places: &[&Path]) -> Result<(), Erreur> {
    let mut notees = lire(&atelier.racine);
    if notees.version > VERSION {
        return Err(trop_recent());
    }
    let mut neuves = Vec::new();
    for source in &atelier.fiche.sources {
        let Ok(racine) = sources.racine(&source.id) else { continue };
        let chemins = places.iter().filter_map(|place| relatif(&racine, place));
        neuves.extend(chemins.map(|chemin| Copie { source: source.id.clone(), chemin }).filter(|copie| !notees.copies.contains(copie)));
    }
    if neuves.is_empty() {
        return Ok(());
    }
    notees.copies.extend(neuves);
    // ponytail: les plus anciennes s'oublient passé la borne ; les effacer quand leur fichier est parti, si cela gêne.
    let trop = notees.copies.len().saturating_sub(IGNORES_MAX);
    notees.copies.drain(..trop);
    notees.version = VERSION;
    let texte = serde_json::to_vec(&notees).map_err(|e| disque(e.into()))?;
    ecrire(&atelier.racine.join(FICHIER), &texte).map_err(disque)
}

/// Retire du relevé d'une source les copies que Régie y a posées. Lu après le relevé : une copie qui y paraît est déjà notée.
pub(crate) fn ecarter(releve: &mut Releve, atelier: &Path, source: &Id) {
    let notees = lire(atelier).copies;
    let siennes: HashSet<_> = notees.iter().filter(|c| c.source == *source).map(|c| compose(&c.chemin)).collect();
    if !siennes.is_empty() {
        releve.fichiers.retain(|f| !siennes.contains(&compose(&f.chemin)));
    }
}
