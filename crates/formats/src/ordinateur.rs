use crate::{Id, Preferences, RetourEnCours, RetourParIa, Versions};
use regie_langues::LangueAppli;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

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
    /// Projet par projet, le dossier que l'utilisateur a choisi pour ses nouvelles vidéos.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub dossiers_des_nouvelles: BTreeMap<Id, String>,
    /// Le même choix pour les vidéos sans projet, à la place de « Mes vidéos ».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nouvelles_sans_projet: Option<String>,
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
        Self { version: VERSION_REGLAGES, atelier: None, sources: BTreeMap::new(), exemple: None, porte_ia: false, langue: None, versions: Versions::default(), preferences: Preferences::default(), retour: None, retour_ia: None, nouvelles: NouvellesDites::default(), dossiers_des_nouvelles: BTreeMap::new(), nouvelles_sans_projet: None }
    }
}

/// Où naît une vidéo créée sans désigner de dossier.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OuNaissent {
    /// Dans un projet, le chemin court relatif à lui ; sinon le chemin entier, ou « Mes vidéos ».
    pub montre: String,
    /// L'utilisateur a choisi ce dossier : il peut revenir à celui d'origine.
    pub choisi: bool,
}
