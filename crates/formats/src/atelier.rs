use crate::{Compte, Id, Lecon, ListeEtapes};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const VERSION_ATELIER: u32 = 1;

/// Comment lire une source : chaque sous-dossier est une vidéo, ou chaque fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Decoupe {
    Dossier,
    Fichier,
}

/// Un dossier de vidéos de l'utilisateur. Son emplacement dépend de l'ordinateur : il est dans `ReglagesOrdinateur`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Source {
    pub id: Id,
    pub nom: String,
    pub decoupe: Decoupe,
    /// Sous-dossiers ou fichiers dont l'utilisateur a retiré la vidéo : la relecture ne les ramène pas.
    #[serde(default)]
    pub ignores: Vec<String>,
}

/// `atelier.json`, à la racine du dossier de Régie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FicheAtelier {
    pub version: u32,
    pub id: Id,
    pub revision: u32,
    pub listes: Vec<ListeEtapes>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub comptes: Vec<Compte>,
    #[serde(default)]
    pub lecons: Vec<Lecon>,
    pub cree_le: String,
}
