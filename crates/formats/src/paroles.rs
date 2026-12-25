//! Le texte de ce qui est dit dans une vidéo, `paroles/<vidéo>.json`. Écrit par l'écoute, corrigé à la main.
use crate::{Id, Repere};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const VERSION_PAROLES: u32 = 1;

/// Les langues proposées. Le programme en connaît d'autres ; celles qui s'écrivent sans espace attendent un autre découpage en mots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Langue {
    Fr,
    En,
    Es,
    De,
    It,
    Pt,
    Nl,
    Pl,
    Ro,
    Tr,
    Ru,
    Uk,
    Ar,
    Hi,
}

impl Langue {
    pub const TOUTES: [Self; 14] = [Self::Fr, Self::En, Self::Es, Self::De, Self::It, Self::Pt, Self::Nl, Self::Pl, Self::Ro, Self::Tr, Self::Ru, Self::Uk, Self::Ar, Self::Hi];

    /// Tel que `whisper-cli` l'attend et le rend.
    pub fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
            Self::Es => "es",
            Self::De => "de",
            Self::It => "it",
            Self::Pt => "pt",
            Self::Nl => "nl",
            Self::Pl => "pl",
            Self::Ro => "ro",
            Self::Tr => "tr",
            Self::Ru => "ru",
            Self::Uk => "uk",
            Self::Ar => "ar",
            Self::Hi => "hi",
        }
    }

    pub fn du_code(code: &str) -> Option<Self> {
        Self::TOUTES.into_iter().find(|l| l.code() == code)
    }
}

/// Un mot et la ponctuation qui le touche, sans espace autour.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MotDit {
    pub debut_s: f64,
    pub fin_s: f64,
    pub texte: String,
}

/// Son texte est celui de ses mots, séparés par une espace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Phrase {
    /// Change à chaque écoute.
    pub id: Id,
    pub debut_s: f64,
    pub fin_s: f64,
    pub mots: Vec<MotDit>,
    /// Récrite par l'utilisateur.
    #[serde(default)]
    pub corrigee: bool,
}

impl Phrase {
    pub fn texte(&self) -> String {
        self.mots.iter().map(|m| m.texte.as_str()).collect::<Vec<_>>().join(" ")
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paroles {
    pub version: u32,
    pub revision: u64,
    pub video: Id,
    /// Le fichier écouté.
    pub repere: Repere,
    /// `None` : le programme en a reconnu une que Régie ne propose pas.
    #[serde(default)]
    pub langue: Option<Langue>,
    /// Le modèle qui a écouté.
    pub modele: String,
    pub ecoutees_le: String,
    /// Dans l'ordre où elles sont dites. Vide : personne n'y parle.
    #[serde(default)]
    pub phrases: Vec<Phrase>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FormatSousTitres {
    Srt,
    Vtt,
}
