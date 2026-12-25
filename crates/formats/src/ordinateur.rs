use crate::{Id, Versions};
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
    /// Rempli tant qu'on est dans l'exemple : où sont ses sources à lui. `atelier` et `sources` restent ceux de l'utilisateur.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exemple: Option<BTreeMap<Id, String>>,
    pub porte_ia: bool,
    pub versions: Versions,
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
        Self { version: VERSION_REGLAGES, atelier: None, sources: BTreeMap::new(), exemple: None, porte_ia: false, versions: Versions::default() }
    }
}
