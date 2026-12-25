//! Les idées et les accroches gardées pour plus tard.
use crate::Id;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use ts_rs::TS;

pub const VERSION_IDEE: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GenreIdee {
    /// De quoi parler.
    Idee,
    /// La première phrase d'une vidéo. Elle peut servir plusieurs fois.
    Accroche,
}

/// Ce que l'utilisateur en écrit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Note {
    pub genre: GenreIdee,
    pub phrase: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub etiquettes: BTreeSet<String>,
    /// En `https://` ; vide s'il n'y en a pas.
    #[serde(default)]
    pub lien: String,
}

/// `idees/<id>.json`. Les vidéos qui en viennent la désignent, dans leur propre fiche : elle ne les connaît pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Idee {
    pub version: u32,
    pub id: Id,
    pub revision: u32,
    pub note: Note,
    pub creee_le: String,
    pub modifiee_le: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct IdeeVue {
    pub idee: Idee,
    /// Les vidéos qui en viennent, la plus récente d'abord.
    pub videos: Vec<Id>,
}

/// Une vidéo qui n'a encore aucune image, prête à ouvrir.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct VideoCreee {
    pub video: Id,
    /// À redonner à `annuler`.
    pub action: Id,
}
