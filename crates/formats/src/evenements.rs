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
    Questions,
    Automations,
    Metricool,
    /// Le modèle qui écoute est arrivé ou parti.
    OutilEcoute,
    /// La page du téléphone s'est ouverte, a été vue, ou s'est fermée.
    Envoi,
    /// La porte des IA s'est ouverte, fermée, ou vient de servir.
    PorteIa,
    /// Tout ce qui est à l'écran est à redire dans l'autre langue.
    Langue,
    /// Une habitude a changé, ou ce que l'ordinateur permet.
    Preferences,
    /// Une sauvegarde de plus, ou de moins.
    Sauvegardes,
    /// Un numéro plus récent vient d'être lu.
    Version,
    /// Une IA vient d'écrire : de quoi le dire, et l'annuler.
    ParIa { quoi: String, video: Option<Id>, action: Id },
    /// Une IA vient de préparer un envoi : lui seul peut scanner le code.
    EnvoiParIa,
    /// Une IA vient de revenir à une sauvegarde : l'historique est revenu avec, et n'en dit rien.
    RetourParIa,
    Travail { travail: Travail },
    /// Tout est prêt : la fenêtre de Régie peut dessiner les images de cet export, avec `CommencerExport`.
    Export { travail: Id },
}
