//! La langue de l'appli : une seule pour tout le programme, choisie par l'utilisateur.
mod accord;
mod chiffres;

pub use accord::accorder;
pub use chiffres::{en_chiffres, virgule};
pub use regie_dit::dit;

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};
use ts_rs::TS;

/// Celle des menus et des messages. `Langue` est celle qu'on parle dans une vidéo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum LangueAppli {
    #[default]
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "zh-Hant")]
    ZhHant,
}

impl LangueAppli {
    pub const TOUTES: [Self; 6] = [Self::Fr, Self::En, Self::Es, Self::It, Self::Ru, Self::ZhHant];

    /// Celui des pages web et des réglages.
    pub fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
            Self::Es => "es",
            Self::It => "it",
            Self::Ru => "ru",
            Self::ZhHant => "zh-Hant",
        }
    }

    pub fn du_code(code: &str) -> Option<Self> {
        Self::TOUTES.into_iter().find(|langue| langue.code() == code)
    }

    /// La première que Régie parle, dans l'ordre de préférence de l'ordinateur ; sinon l'anglais. Le chinois simplifié reçoit le
    /// traditionnel : un lecteur de l'un déchiffre l'autre mieux que l'anglais.
    pub fn du_systeme<'a>(preferees: impl IntoIterator<Item = &'a str>) -> Self {
        preferees.into_iter().find_map(|preferee| match preferee.split(['-', '_']).next()?.to_ascii_lowercase().as_str() {
            "fr" => Some(Self::Fr),
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            "it" => Some(Self::It),
            "ru" => Some(Self::Ru),
            "zh" => Some(Self::ZhHant),
            _ => None,
        }).unwrap_or(Self::En)
    }
}

static COURANTE: AtomicU8 = AtomicU8::new(LangueAppli::Fr as u8);

pub fn courante() -> LangueAppli {
    LangueAppli::TOUTES.get(usize::from(COURANTE.load(Ordering::Relaxed))).copied().unwrap_or_default()
}

pub fn parler(langue: LangueAppli) {
    COURANTE.store(langue as u8, Ordering::Relaxed);
}
