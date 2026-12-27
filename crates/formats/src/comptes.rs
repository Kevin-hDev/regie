//! Les comptes de l'utilisateur, et ce que Régie contrôle avant qu'une vidéo y sorte.
use crate::{Id, Modele, Reseau};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Taille {
    pub largeur: u32,
    pub hauteur: u32,
}

/// Ce qu'un réseau attend d'une vidéo de ce compte. null : rien à contrôler.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Limites {
    /// Une vidéo plus grande, dans les mêmes proportions, convient aussi.
    #[serde(default)]
    pub taille: Option<Taille>,
    #[serde(default)]
    pub duree_min_s: Option<f64>,
    #[serde(default)]
    pub duree_max_s: Option<f64>,
    /// Comptée comme le réseau la compte : voir `Reseau::longueur`.
    #[serde(default)]
    pub legende_max: Option<u32>,
}

/// Le volume voulu. Un repère de Régie : aucun réseau ne publie le sien.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RegleSon {
    pub lufs: f64,
    /// De part et d'autre de `lufs`.
    pub ecart: f64,
    pub crete_max_db: f64,
}

impl Default for RegleSon {
    fn default() -> Self {
        Self { lufs: -14.0, ecart: 1.0, crete_max_db: -1.0 }
    }
}

/// Un nom, et les réseaux où il publie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Compte {
    pub id: Id,
    pub nom: String,
    pub reseaux: BTreeMap<Reseau, Limites>,
    /// Comment s'appelle `autre` ; vide si le compte ne s'en sert pas.
    #[serde(default)]
    pub autre: String,
    #[serde(default)]
    pub son: RegleSon,
    /// À partir de combien de secondes un passage figé se marque sur la règle du temps. null : jamais.
    #[serde(default = "fige_de_depart")]
    pub fige_s: Option<f64>,
    /// L'heure à laquelle ses vidéos sortent d'habitude, `HH:MM` sur 24 heures. null : aucune.
    #[serde(default)]
    pub heure: Option<String>,
}

/// Aussi celui d'une vidéo sans compte.
pub const FIGE_DEPART_S: f64 = 1.5;

fn fige_de_depart() -> Option<f64> {
    Some(FIGE_DEPART_S)
}

/// De quoi remplir d'avance un compte neuf. Tous les réseaux y sont : l'écran garde ceux que l'utilisateur coche.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct CompteType {
    pub modele: Modele,
    pub reseaux: BTreeMap<Reseau, Limites>,
    pub son: RegleSon,
    pub fige_s: Option<f64>,
}

impl CompteType {
    pub fn de(modele: Modele) -> Self {
        // Un podcast filmé en plan fixe serait marqué d'un bout à l'autre.
        let fige_s = fige_de_depart().filter(|_| modele != Modele::Podcast);
        Self { modele, reseaux: Reseau::TOUS.map(|r| (r, r.limites(modele))).into(), son: RegleSon::default(), fige_s }
    }
}
