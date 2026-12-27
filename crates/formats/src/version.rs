//! La nouvelle version : Régie prévient, et l'installe quand on le lui demande.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// La page du projet. Le seul endroit où elle est écrite.
pub const DEPOT: &str = "https://github.com/Kevin-hDev/regie";

/// Ce que Régie sait des versions sorties. Vit dans `reglages.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Versions {
    pub chercher: bool,
    /// La dernière demande à GitHub, réussie ou non.
    pub demandee_le: Option<String>,
    /// Le dernier numéro lu, plus récent ou non.
    pub lue: Option<String>,
}

impl Default for Versions {
    fn default() -> Self {
        Self { chercher: true, demandee_le: None, lue: None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VersionVue {
    /// L'interrupteur, tel que l'utilisateur l'a laissé.
    pub chercher: bool,
    /// Un numéro plus récent que celui-ci. null : aucun connu.
    pub nouvelle: Option<String>,
    /// Régie sait se mettre à jour toute seule ici. Sinon : la page.
    pub installable: bool,
    /// L'adresse du projet.
    pub depot: String,
    /// La page où télécharger la dernière version.
    pub page: String,
}
