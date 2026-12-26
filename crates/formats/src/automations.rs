//! Les automations : quelqu'un écrit un mot, une réponse part toute seule. Elles vivent dans leur outil ; Régie les montre.
use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const VERSION_AUTOMATION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EtatAutomation {
    EnService,
    Coupee,
    /// Jamais mise en service.
    Brouillon,
}

/// Ce qui la fait partir.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GenreDeclencheur {
    Commentaire,
    MessagePrive,
    ReponseStory,
    /// Le compte est cité dans une story.
    Mention,
    /// Le premier message de quelqu'un.
    Bienvenue,
    /// Un bouton d'une autre automation, par exemple.
    Autre,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Declencheur {
    pub genre: GenreDeclencheur,
    /// Vide : n'importe quel texte.
    #[serde(default)]
    pub mots: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BoutonMessage {
    pub texte: String,
    /// Vide : il mène au message suivant.
    #[serde(default)]
    pub lien: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MessageAutomation {
    pub texte: String,
    #[serde(default)]
    pub boutons: Vec<BoutonMessage>,
    /// « Si la personne est abonnée », « Après « Je le veux » ». Vide : toujours.
    #[serde(default)]
    pub quand: String,
}

/// Ce qu'on sait d'une automation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ContenuAutomation {
    pub nom: String,
    /// « Fewchat », « ManyChat »…
    pub outil: String,
    pub etat: EtatAutomation,
    pub declencheurs: Vec<Declencheur>,
    #[serde(default)]
    pub compte: String,
    /// null : pas noté.
    #[serde(default)]
    pub abonnes_seulement: Option<bool>,
    /// Sous le commentaire : l'une d'elles, au hasard.
    #[serde(default)]
    pub reponses: Vec<String>,
    #[serde(default)]
    pub messages: Vec<MessageAutomation>,
    /// Sous quelle publication, avec des mots.
    #[serde(default)]
    pub publication: String,
    /// L'adresse de cette publication.
    #[serde(default)]
    pub lien: String,
    #[serde(default)]
    pub video: Option<Id>,
    /// Un jour, « 2026-05-14 ».
    #[serde(default)]
    pub creee_le: Option<String>,
    /// Le nombre de fois où elle est partie. null : pas noté, jamais zéro.
    #[serde(default)]
    pub envoyes: Option<u64>,
    /// Les personnes qui ont touché un bouton.
    #[serde(default)]
    pub clics: Option<u64>,
}

/// Une automation notée dans Régie, par l'utilisateur ou par son IA.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Automation {
    pub version: u32,
    pub id: Id,
    pub revision: u32,
    pub contenu: ContenuAutomation,
    pub notee_le: String,
    pub modifiee_le: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum OrigineAutomation {
    /// `disparue` : elle est notée comme venant de Fewchat, et le Fewchat connecté ne la montre pas.
    Notee { automation: Id, le: String, disparue: bool },
    /// Lue dans Fewchat. `page` : où la changer.
    Fewchat { page: String, le: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct AutomationVue {
    /// Unique dans la liste, et la même d'une lecture à l'autre.
    pub cle: String,
    pub contenu: ContenuAutomation,
    pub origine: OrigineAutomation,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FewchatVu {
    /// Cet ordinateur sait le lire et garder son mot de passe.
    pub possible: bool,
    /// null : pas connecté.
    pub adresse: Option<String>,
    pub connexion: Option<ConnexionFewchat>,
    pub lu_le: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct AutomationsVues {
    /// En service d'abord.
    pub liste: Vec<AutomationVue>,
    pub fewchat: FewchatVu,
}

/// Comment l'utilisateur a ouvert son Fewchat à Régie.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ConnexionFewchat {
    #[default]
    MotDePasse,
    /// `jusqu_au` : null si Fewchat ne le dit pas.
    Instagram { jusqu_au: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum CleFewchat {
    MotDePasse { secret: Secret },
    /// Ce que Fewchat remet au navigateur une fois l'utilisateur reconnu par Instagram. Elle ouvre autant que le mot de passe.
    Session { secret: Secret },
}

/// Une clé en route vers le trousseau. Elle ne s'écrit nulle part, pas même dans une trace.
#[derive(Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(transparent)]
#[ts(export)]
pub struct Secret(String);

impl Secret {
    pub fn lire(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Secret {
    fn from(secret: &str) -> Self {
        Self(secret.to_owned())
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret")
    }
}

pub const VERSION_FEWCHAT: u32 = 1;

/// `fewchat.json`, dans les données de cet ordinateur : ce que la dernière lecture a rendu. Il est là : Fewchat est connecté.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CopieFewchat {
    pub version: u32,
    /// « https://… », sans rien après l'hôte.
    pub adresse: String,
    /// Absente des premiers fichiers : on ne s'y connectait que par mot de passe.
    #[serde(default)]
    pub connexion: ConnexionFewchat,
    pub lu_le: String,
    pub automations: Vec<AutomationLue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AutomationLue {
    /// Son numéro dans Fewchat.
    pub numero: u64,
    pub contenu: ContenuAutomation,
}
