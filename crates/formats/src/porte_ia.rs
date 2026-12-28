//! La porte des IA : ce que l'utilisateur fait dans Régie, son IA le fait par ici. Fermée tant qu'il ne l'ouvre pas.
use crate::{Chiffres, Id, Note, Reseau};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use ts_rs::TS;

pub const VERSION_PORTE_IA: u32 = 3;

/// Un guide par besoin. `Actions` : la forme exacte de chacune.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuideIa {
    Ranger,
    Avancer,
    Finition,
    Sorties,
    Chiffres,
    Idees,
    Automations,
    Actions,
}

/// Tout ce qu'une IA peut demander. `Agir` porte les actions de l'appli telles quelles ; le reste est plus court à écrire pour une IA :
/// une étape s'y dit par son nom, un script sans connaître les identifiants.
/// Les longueurs se vérifient dans l'action que chaque demande devient.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum DemandeIa {
    // Lire
    /// Comment tenir Régie : par où commencer, ou un sujet précis.
    Guide { sujet: Option<GuideIa> },
    /// Ce qui attend dans l'atelier, et le guide qui dit comment le faire.
    AFaire {},
    /// `etape` : son nom, tel que cette lecture le montre. `page` : à partir de 1.
    LireVideos { etape: Option<String>, page: Option<u32> },
    LireVideo { video: Id },
    /// Où est son dossier sur l'ordinateur, pour y ranger ce que l'IA fabrique.
    LireDossier { video: Id },
    /// Les retours encore ouverts, d'une vidéo ou de toutes, le plus ancien d'abord.
    LireRetours { video: Option<Id> },
    LireTexte { video: Id, chemin: String },
    LireParoles { video: Id },
    LireErreurs {},
    LireIdees {},
    /// Les réponses automatiques en message privé, et si Régie lit Fewchat elle-même.
    LireAutomations {},
    LireChiffres {},
    Chercher { texte: String },

    // Écrire
    /// L'utilisateur répond quand il revient ; l'IA continue le reste.
    PoserQuestion { texte: String, video: Option<Id>, #[serde(default)] choix: Vec<String> },
    /// Dans « Mes vidéos », à la première étape de la première liste.
    CreerVideo { titre: String, idee: Option<Id> },
    /// `etape` : son nom, comme dans `LireVideos`.
    ChangerEtape { videos: Vec<Id>, etape: String },
    /// `fait` : le retour passe à « fait », sauf s'il est clos.
    RepondreRetour { video: Id, retour: Id, reponse: String, fait: bool },
    /// Toujours une nouvelle : celles qui existent ne se changent pas d'ici.
    NoterIdee { note: Note },
    /// `chemin` null : le premier script d'une vidéo qui n'en a pas. Sinon, un script ou une légende de cette vidéo, avec l'`empreinte` de sa lecture.
    EcrireScript { video: Id, chemin: Option<String>, contenu: String, empreinte: Option<String> },
    EcrireLegende { video: Id, reseau: Reseau, texte: String },
    /// Toujours un nouveau relevé.
    NoterChiffres { video: Id, reseau: Reseau, le: String, chiffres: Chiffres },
    /// Le fichier que l'utilisateur regardera.
    MontrerVersion { video: Id, chemin: String },
    /// Un lot : il s'annule d'un geste. `quoi` : ce qu'en dira l'historique. Chaque action se vérifie à part, une refusée laisse passer les autres.
    Agir { quoi: String, actions: Vec<Value> },
}

impl DemandeIa {
    pub fn est_une_ecriture(&self) -> bool {
        match self {
            Self::LireVideos { .. } | Self::LireVideo { .. } | Self::LireDossier { .. } | Self::LireRetours { .. } | Self::LireTexte { .. } | Self::LireParoles { .. } => false,
            Self::Guide { .. } | Self::AFaire {} | Self::LireErreurs {} | Self::LireIdees {} | Self::LireAutomations {} | Self::LireChiffres {} | Self::Chercher { .. } => false,
            Self::PoserQuestion { .. } | Self::CreerVideo { .. } | Self::ChangerEtape { .. } => true,
            Self::RepondreRetour { .. } | Self::NoterIdee { .. } | Self::EcrireScript { .. } => true,
            Self::EcrireLegende { .. } | Self::NoterChiffres { .. } | Self::MontrerVersion { .. } | Self::Agir { .. } => true,
        }
    }
}

/// `porte.json` : où joindre Régie ouverte, et de quoi se faire reconnaître. Neuf à chaque ouverture, effacé à la fermeture.
/// Ni lui ni une lettre n'ont de `Debug` : leur jeton ne peut pas finir dans une trace.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdressePorte {
    pub version: u32,
    pub port: u16,
    pub jeton: String,
}

/// Ce que l'IA envoie d'abord : `hasard`, neuf à chaque fois, dont Régie rend la preuve.
/// Après un arrêt brutal, `porte.json` reste, et un autre programme peut avoir pris son port : ni le jeton ni la demande ne partent avant la preuve.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SalutIa {
    pub hasard: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreuveIa {
    pub preuve: String,
}

/// HMAC-SHA-256 (RFC 2104) : seul qui a le jeton sait la calculer, et elle n'en dit rien.
pub fn preuve(jeton: &str, hasard: &str) -> String {
    let mut cle = [0; 64];
    if jeton.len() > cle.len() {
        cle[..32].copy_from_slice(&Sha256::digest(jeton));
    } else {
        cle[..jeton.len()].copy_from_slice(jeton.as_bytes());
    }
    let dedans = Sha256::new().chain_update(cle.map(|o| o ^ 0x36)).chain_update(hasard).finalize();
    Sha256::new().chain_update(cle.map(|o| o ^ 0x5c)).chain_update(dedans).finalize().iter().map(|o| format!("{o:02x}")).collect()
}

/// Une ligne du branchement à Régie ouverte. `demande` reste brute jusqu'à ce que le jeton soit reconnu.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LettreIa<D> {
    pub version: u32,
    pub jeton: String,
    pub demande: D,
}

/// La ligne rendue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetourIa<D> {
    Donnees(D),
    /// Une phrase, sans détail interne.
    Refus(String),
}

/// Claude Code, sur cet ordinateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ClaudeCode {
    /// Régie ne le trouve pas. Il est peut-être là, ailleurs que d'habitude.
    Absent,
    ABrancher,
    /// Il a le skill de Régie, et ses outils.
    Branche,
}

/// De quoi brancher une IA, à copier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Branchement {
    /// Pour Claude Code, dans un terminal : deux lignes.
    pub commande: String,
    /// Pour les autres : le réglage qu'elles attendent, en JSON.
    pub reglage: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PorteIaVue {
    /// L'interrupteur, tel que l'utilisateur l'a laissé.
    pub ouverte: bool,
    /// null : porte fermée, ou empêchée.
    pub branchement: Option<Branchement>,
    /// Pourquoi la porte ne s'ouvre pas alors que l'interrupteur est allumé.
    pub empechee: Option<String>,
    /// La dernière demande reçue depuis l'ouverture de Régie.
    pub derniere_le: Option<String>,
}
