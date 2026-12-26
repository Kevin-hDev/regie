//! Ce qu'une IA demande à l'utilisateur sans s'arrêter : il répond quand il revient, elle lit sa réponse au passage suivant.
use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const VERSION_QUESTION: u32 = 1;

/// `questions/<id>.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Question {
    pub version: u32,
    pub id: Id,
    pub revision: u32,
    pub texte: String,
    /// Celle dont il s'agit. Elle a pu être retirée depuis.
    #[serde(default)]
    pub video: Option<Id>,
    /// Des réponses toutes prêtes ; l'utilisateur peut toujours en écrire une autre.
    #[serde(default)]
    pub choix: Vec<String>,
    /// Vide tant qu'elle attend.
    #[serde(default)]
    pub reponse: String,
    pub creee_le: String,
    pub modifiee_le: String,
}

impl Question {
    pub fn attend(&self) -> bool {
        self.reponse.is_empty()
    }
}
