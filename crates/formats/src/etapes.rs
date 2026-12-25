use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Ce qu'il faut pour sortir d'une étape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Exigence {
    Video,
    Script,
    Couverture,
    Legende,
    /// Posée et à jour, déjà dans la vidéo, ou aucune exprès.
    Musique,
    AucunRetour,
    /// Aucun point du contrôle ne reste à régler.
    Controle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtapeListe {
    pub id: Id,
    pub nom: String,
    pub exigences: Vec<Exigence>,
}

/// Une suite d'étapes : « Vidéo courte », « Podcast »… Chaque vidéo suit la sienne.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ListeEtapes {
    pub id: Id,
    pub nom: String,
    pub etapes: Vec<EtapeListe>,
}

/// Où en est une vidéo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Etape {
    /// Déjà là à l'ajout de sa source, pas encore classée : ne compte dans aucun « il manque ».
    ATrier,
    EnCours { liste: Id, etape: Id },
    Publiee,
    Abandonnee,
}

/// Les quatre listes toutes faites du premier lancement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Modele {
    VideoCourte,
    VideoLongue,
    Podcast,
    Vide,
}

impl Modele {
    pub const TOUS: [Self; 4] = [Self::VideoCourte, Self::VideoLongue, Self::Podcast, Self::Vide];
}
