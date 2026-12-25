//! Les « erreurs à ne plus refaire ». `Lecon` dans le code : `Erreur` y dit déjà autre chose.
use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Comment on sait si elle est revenue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Verification {
    /// L'utilisateur regarde, et le dit.
    ARegarder {},
    /// Un passage figé d'au moins cette durée, sauf s'il est voulu. Même sens que `Compte::fige_s`.
    Fige { des_s: f64 },
    /// Ces trois-là, le contrôle les mesure déjà : l'erreur s'affiche avec son point, sans compter deux fois.
    Volume {},
    Duree {},
    Format {},
}

/// D'où elle vient.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct Exemple {
    pub video: Id,
    pub instant_s: f64,
}

/// Ce que l'utilisateur écrit d'une erreur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Consigne {
    pub phrase: String,
    #[serde(default)]
    pub exemple: Option<Exemple>,
    pub verification: Verification,
    /// null : pour toutes les vidéos.
    #[serde(default)]
    pub compte: Option<Id>,
    /// Gardée, mais plus contrôlée.
    #[serde(default)]
    pub au_repos: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Lecon {
    pub id: Id,
    pub consigne: Consigne,
    pub creee_le: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct LeconVue {
    pub lecon: Lecon,
    /// Le titre de la vidéo d'exemple ; null si elle n'est plus dans Régie.
    pub exemple: Option<String>,
    /// Les vidéos où elle est revenue depuis, la plus récente d'abord.
    pub revenue_dans: Vec<Id>,
}
