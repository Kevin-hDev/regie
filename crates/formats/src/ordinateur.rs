use crate::Id;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION_REGLAGES: u32 = 1;

/// Ce qui ne vaut que pour cet ordinateur, gardé hors de l'atelier. Les écrans n'en voient jamais les chemins bruts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReglagesOrdinateur {
    pub version: u32,
    pub atelier: Option<String>,
    pub sources: BTreeMap<Id, String>,
}

impl Default for ReglagesOrdinateur {
    fn default() -> Self {
        Self { version: VERSION_REGLAGES, atelier: None, sources: BTreeMap::new() }
    }
}
