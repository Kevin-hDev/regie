use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Un endroit de l'image, de 0 à 1 depuis le coin en haut à gauche.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EtatRetour {
    Ouvert,
    Fait,
    Clos,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Auteur {
    #[default]
    Utilisateur,
    Ia,
    /// Lu par Régie chez Metricool : des chiffres seulement.
    Metricool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Retour {
    pub id: Id,
    pub instant_s: f64,
    pub texte: String,
    #[serde(default)]
    pub point: Option<Point>,
    pub etat: EtatRetour,
    #[serde(default)]
    pub reponse: Option<String>,
    #[serde(default)]
    pub reponse_par: Auteur,
    #[serde(default)]
    pub par: Auteur,
    pub cree_le: String,
}
