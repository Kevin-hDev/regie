use crate::{Id, Preferences, RetourEnCours, RetourParIa, Versions};
use regie_langues::LangueAppli;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

pub const VERSION_REGLAGES: u32 = 1;

/// Ce qui ne vaut que pour cet ordinateur, gardé hors de l'atelier. Les écrans n'en voient jamais les chemins bruts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReglagesOrdinateur {
    pub version: u32,
    pub atelier: Option<String>,
    pub sources: BTreeMap<Id, String>,
    /// Rempli tant qu'on est dans l'exemple : où sont ses sources à lui. `atelier` et `sources` restent ceux de l'utilisateur.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exemple: Option<BTreeMap<Id, String>>,
    pub porte_ia: bool,
    /// Rien tant que l'utilisateur n'a pas choisi : Régie suit alors l'ordinateur.
    #[serde(deserialize_with = "langue_connue", skip_serializing_if = "Option::is_none")]
    pub langue: Option<LangueAppli>,
    pub versions: Versions,
    pub preferences: Preferences,
    #[serde(deserialize_with = "lisible", skip_serializing_if = "Option::is_none")]
    pub retour: Option<RetourEnCours>,
    #[serde(deserialize_with = "lisible", skip_serializing_if = "Option::is_none")]
    pub retour_ia: Option<RetourParIa>,
    #[serde(deserialize_with = "lisible")]
    pub nouvelles: NouvellesDites,
}

/// Ce que les notifications ont déjà dit : rien ne se redit au lancement suivant.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NouvellesDites {
    /// Jusqu'où les questions et les heures de sortie ont été regardées. Rien : jamais encore.
    pub regard: Option<String>,
    /// Le numéro de la dernière version dite.
    pub version: Option<String>,
}

/// Une langue qu'une version plus récente a ajoutée ne rend pas tout le fichier illisible.
fn langue_connue<'de, D: Deserializer<'de>>(source: D) -> Result<Option<LangueAppli>, D::Error> {
    Ok(Option::<String>::deserialize(source)?.and_then(|code| LangueAppli::du_code(&code)))
}

/// Retouché à la main, il ne rend pas non plus le fichier illisible.
fn lisible<'de, T: DeserializeOwned + Default, D: Deserializer<'de>>(source: D) -> Result<T, D::Error> {
    Ok(serde_json::from_value(serde_json::Value::deserialize(source)?).unwrap_or_default())
}

impl ReglagesOrdinateur {
    /// Où sont les sources de l'atelier ouvert.
    pub fn emplacements(&self) -> &BTreeMap<Id, String> {
        self.exemple.as_ref().unwrap_or(&self.sources)
    }

    pub fn emplacements_mut(&mut self) -> &mut BTreeMap<Id, String> {
        self.exemple.as_mut().unwrap_or(&mut self.sources)
    }
}

impl Default for ReglagesOrdinateur {
    fn default() -> Self {
        Self { version: VERSION_REGLAGES, atelier: None, sources: BTreeMap::new(), exemple: None, porte_ia: false, langue: None, versions: Versions::default(), preferences: Preferences::default(), retour: None, retour_ia: None, nouvelles: NouvellesDites::default() }
    }
}
