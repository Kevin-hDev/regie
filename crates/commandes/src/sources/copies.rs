//! Les copies d'export posées dans un projet suivi : la relecture ne les voit pas. Elles sont notées dans `copies.json`, à part
//! d'`atelier.json` : l'annulation compare celui-ci en entier, et une note de plus empêcherait d'annuler ce qui l'a précédée.
use super::releve::{relatif, Releve};
use crate::atelier::{Atelier, COPIES};
use crate::chemins::lire_morceau;
use crate::ecriture::ecrire;
use crate::erreurs::{disque, trop_recent};
use crate::etat::Sources;
use crate::reconnaitre::compose;
use regie_formats::bornes::{ATELIER_OCTETS, IGNORES_MAX};
use regie_formats::{Erreur, Id};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

const VERSION: u32 = 1;
const ILLISIBLE: &str = "copies.illisible.json";

#[derive(Default, Serialize, Deserialize)]
struct Copies {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    copies: Vec<Copie>,
}

#[derive(Serialize, Deserialize)]
struct Copie {
    source: Id,
    /// Relatif à la source : il vaut sur un autre ordinateur.
    chemin: String,
    /// Sa taille : un autre fichier posé sous ce nom se montre. Sans elle, la note n'écarte rien.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    octets: Option<u64>,
}

/// Pour écrire : plus récent, il ne se récrit pas ; abîmé, il part de côté avant qu'on reparte de zéro.
fn a_completer(atelier: &Path) -> Result<Copies, Erreur> {
    let Some(octets) = lire_morceau(atelier, COPIES, ATELIER_OCTETS)? else { return Ok(Copies::default()) };
    let valeur: serde_json::Value = serde_json::from_slice(&octets).unwrap_or_default();
    if valeur.get("version").and_then(|v| v.as_u64()).is_some_and(|v| v > u64::from(VERSION)) {
        return Err(trop_recent());
    }
    match serde_json::from_value(valeur) {
        Ok(copies) => Ok(copies),
        Err(_) => {
            fs::rename(atelier.join(COPIES), atelier.join(ILLISIBLE)).map_err(disque)?;
            Ok(Copies::default())
        }
    }
}

/// Avant que les fichiers prennent leur place : une coupure ne laisse pas une copie que rien n'écarte.
/// `places` : chacune avec sa taille. Chaque projet qui les contient les note, un projet rangé dans un autre compris.
pub(crate) fn noter(atelier: &Atelier, sources: &Sources, places: &[(&Path, u64)]) -> Result<(), Erreur> {
    let mut neuves = Vec::new();
    for source in &atelier.fiche.sources {
        let Ok(racine) = sources.racine(&source.id) else { continue };
        neuves.extend(places.iter().filter_map(|(place, octets)| Some(Copie { source: source.id.clone(), chemin: relatif(&racine, place)?, octets: Some(*octets) })));
    }
    if neuves.is_empty() {
        return Ok(());
    }
    let mut notees = a_completer(&atelier.racine)?;
    notees.copies.retain(|c| !neuves.iter().any(|neuve| neuve.source == c.source && neuve.chemin == c.chemin));
    notees.copies.extend(neuves);
    // ponytail: les plus anciennes s'oublient passé la borne ; les effacer quand leur fichier est parti, si cela gêne.
    let trop = notees.copies.len().saturating_sub(IGNORES_MAX);
    notees.copies.drain(..trop);
    notees.version = VERSION;
    let texte = serde_json::to_vec(&notees).map_err(|e| disque(e.into()))?;
    ecrire(&atelier.racine.join(COPIES), &texte).map_err(disque)
}

/// Retire du relevé d'une source les copies que Régie y a posées. Lu après le relevé : une copie qui y paraît est déjà notée.
/// Illisible, le fichier passe pour vide : au pire une copie paraît comme une vidéo, qui se retire.
pub(crate) fn ecarter(releve: &mut Releve, atelier: &Path, source: &Id) {
    let octets = lire_morceau(atelier, COPIES, ATELIER_OCTETS).ok().flatten();
    let notees: Copies = octets.and_then(|octets| serde_json::from_slice(&octets).ok()).unwrap_or_default();
    let siennes: HashSet<_> = notees.copies.iter().filter(|c| c.source == *source).filter_map(|c| Some((compose(&c.chemin), c.octets?))).collect();
    if !siennes.is_empty() {
        releve.fichiers.retain(|f| !siennes.contains(&(compose(&f.chemin), f.octets)));
    }
}
