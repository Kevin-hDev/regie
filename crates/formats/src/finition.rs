//! Ce que Régie fabrique à côté d'une vidéo, et les textes qui l'accompagnent.
use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Où une vidéo peut sortir.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Reseau {
    Tiktok,
    Instagram,
    Youtube,
    Facebook,
    Linkedin,
    X,
    Autre,
}

/// Un fichier écrit par Régie dans le dossier d'une vidéo : le seul qu'elle ait le droit de remplacer, et seulement tant
/// que son contenu est l'une de ses propres versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Fabrique {
    /// Relatif à la source.
    pub chemin: String,
    /// SHA-256 des versions que Régie y a écrites, la dernière à la fin.
    pub empreintes: Vec<String>,
    /// La version finale seulement : la vidéo sans musique dont elle est partie.
    #[serde(default)]
    pub depart: Option<String>,
    /// La version finale seulement : l'empreinte de tout ce qui l'a produite.
    #[serde(default)]
    pub reglages: String,
    /// La couverture seulement : l'image de la bibliothèque dont elle est partie.
    #[serde(default)]
    pub element: Option<Id>,
    pub le: String,
}

/// D'où vient l'image d'une couverture.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum DepartCouverture {
    /// Une image de la vidéo.
    Instant { instant_s: f64 },
    /// Un fichier choisi ou déposé.
    Fichier { lieu: String },
    /// Une image de la bibliothèque.
    Element { element: Id },
}

/// Un fichier à montrer dans le Finder ou l'Explorateur, ou à glisser vers une autre appli.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Cible {
    Video { video: Id, chemin: String },
    Element { element: Id },
    Preuve { element: Id, preuve: Id },
}
