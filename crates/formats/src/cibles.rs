use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Un fichier à montrer dans le Finder ou l'Explorateur, à glisser vers une autre appli, à transformer ou à envoyer.
/// Les écrans ne le désignent que par ce que Régie leur a donné : aucun chemin complet ne vient d'eux.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Cible {
    Video { video: Id, chemin: String },
    Element { element: Id },
    Preuve { element: Id, preuve: Id },
    /// Un fichier que l'utilisateur vient de choisir ou de déposer.
    Lieu { lieu: String },
    /// Un fichier d'une source, qu'une vidéo s'en serve ou non.
    Source { source: Id, chemin: String },
    /// Ce qu'un travail de la boîte à outils a fabriqué.
    Ouvrage { travail: Id },
    /// Le journal de Régie, à montrer à qui aide à comprendre une panne.
    Journal {},
}

/// Un fichier à ajouter à un montage, désigné comme un `Cible` : aucun chemin complet ne vient des écrans.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum AjoutMontage {
    /// Un fichier que l'utilisateur vient de choisir ou de déposer.
    Lieu { lieu: String },
    /// Un fichier d'une source, qu'une vidéo s'en serve ou non.
    Fichier { source: Id, chemin: String },
    /// Un son de la bibliothèque.
    Element { element: Id },
    /// Un bruitage livré avec Régie, seul dans sa demande. La première fois, il entre dans la bibliothèque.
    Livre { cle: Id },
}
