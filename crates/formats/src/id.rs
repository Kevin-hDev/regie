use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Un identifiant : 1 à 40 lettres minuscules, chiffres ou tirets. Il sert de nom de fichier, rien d'autre n'y entre.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(try_from = "String", into = "String")]
#[ts(export, type = "string")]
pub struct Id(String);

impl Id {
    /// Pour un nom écrit dans le code.
    pub(crate) fn fixe(texte: &str) -> Self {
        Self(texte.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Id {
    type Error = &'static str;
    fn try_from(texte: String) -> Result<Self, Self::Error> {
        let sain = (1..=40).contains(&texte.len()) && texte.bytes().all(|o| o.is_ascii_lowercase() || o.is_ascii_digit() || o == b'-');
        if sain { Ok(Self(texte)) } else { Err("identifiant invalide") }
    }
}

impl From<Id> for String {
    fn from(id: Id) -> Self {
        id.0
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
