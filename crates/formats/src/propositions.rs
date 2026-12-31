//! Ce que Régie trouve dans un dossier ou un dépôt, avant et après l'avoir enregistré.
use crate::{Decoupe, Genre, Id, Role};
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Une vidéo trouvée dans un dossier, avant que rien ne soit enregistré.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct VideoProposee {
    pub titre: String,
    pub dossier: String,
    /// Pour l'écran : chemins relatifs au dossier de la vidéo, ou à la source quand une vidéo est un fichier.
    pub pieces: BTreeMap<Role, String>,
    pub fichiers: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Proposition {
    pub nom: String,
    pub lieu: String,
    /// La façon de lire retenue, d'office ou par l'utilisateur.
    pub decoupe: Decoupe,
    pub videos: Vec<VideoProposee>,
    /// Vidéos et sons laissés de côté avec cette façon de lire.
    pub laisses: u32,
    /// Les sons d'un dossier sans aucune vidéo, qui peut alors être un dossier de sons ; 0 sinon.
    pub sons_seuls: u32,
    pub tronque: bool,
}

/// Où tombe un fichier déposé sur la fenêtre.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Depot {
    /// Déjà dans une source. La vidéo est null si elle n'a pas encore de fiche.
    Connu { nom: String, video: Option<Id> },
    Dossier { nom: String, lieu: String },
    /// `dossier` : le lieu de celui qui contient le fichier, prêt à être examiné puis ajouté.
    Ailleurs { nom: String, lieu: String, dossier: String, genre: Genre, octets: u64 },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Bilan {
    pub ajoutees: u32,
    pub retrouvees: u32,
    pub introuvables: u32,
    pub sources_absentes: u32,
}
