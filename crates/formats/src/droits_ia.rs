//! Ce que l'utilisateur laisse faire à son IA par Régie. Il ne garde que ses refus : un droit ajouté plus tard est donc accordé.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DroitIa {
    /// Les créer, les ranger, les renommer, dire où elles vont.
    Videos,
    /// Scripts, légendes, retours, idées, erreurs à ne plus refaire.
    Textes,
    /// Musique, couverture, bibliothèque, boîte à outils, exports.
    Fabriquer,
    /// Dates, liens, chiffres.
    Sorties,
    /// Retirer une fiche, un retour, une idée, un morceau : cela s'annule.
    Retirer,
    /// Mettre des fichiers à la corbeille de l'ordinateur.
    Jeter,
    /// L'historique, les anciennes versions, les images gardées, le modèle d'écoute : cela ne s'annule pas.
    Vider,
    /// Défaire ou refaire ce que l'utilisateur a fait. Une IA défait toujours ses propres gestes.
    Annuler,
    /// Revenir à l'une d'elles, et en changer le nombre.
    Sauvegardes,
    /// Préparer des fichiers pour le téléphone.
    Envoi,
    /// Désigner un dossier ou un fichier de l'ordinateur.
    Dossiers,
    Reglages,
}

impl DroitIa {
    pub const TOUS: [Self; 12] = [
        Self::Videos,
        Self::Textes,
        Self::Fabriquer,
        Self::Sorties,
        Self::Retirer,
        Self::Jeter,
        Self::Vider,
        Self::Annuler,
        Self::Sauvegardes,
        Self::Envoi,
        Self::Dossiers,
        Self::Reglages,
    ];
}
