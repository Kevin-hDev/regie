use crate::{Id, Travail};
use serde::Serialize;
use ts_rs::TS;

/// Ce que Régie annonce d'elle-même : l'écran relit ce qui a changé.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Evenement {
    /// Ces fiches ont changé ; toutes, si la liste est null.
    Videos { videos: Option<Vec<Id>> },
    Atelier,
    Bibliotheque,
    Idees,
    /// Le modèle qui écoute est arrivé ou parti.
    OutilEcoute,
    /// La page du téléphone s'est ouverte, a été vue, ou s'est fermée.
    Envoi,
    Travail { travail: Travail },
}
