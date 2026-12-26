//! Quand une vidéo sort, sur quel réseau, et ce qu'elle y fait. Tout vient de l'utilisateur, de l'IA qu'il a branchée,
//! ou de Metricool s'il l'a connecté.
//! Un instant s'écrit ici comme partout, « 2026-12-25T10:30:00Z ». Les écrans le montrent à l'heure de l'ordinateur.
use crate::{Auteur, Id, Reseau};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Ce qu'un réseau dit d'une vidéo, à un instant donné. null : pas noté, ce qui n'est jamais zéro.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Chiffres {
    #[serde(default)]
    pub vues: Option<u64>,
    #[serde(default)]
    pub jaime: Option<u64>,
    #[serde(default)]
    pub commentaires: Option<u64>,
    #[serde(default)]
    pub partages: Option<u64>,
    #[serde(default)]
    pub enregistrements: Option<u64>,
    #[serde(default)]
    pub temps_moyen_s: Option<f64>,
    /// En pour cent des spectateurs, de 0 à 100.
    #[serde(default)]
    pub partis_avant_3_s: Option<f64>,
}

impl Chiffres {
    /// Ce qui n'est pas noté ici, pris dans `anciens`.
    pub fn completes(self, anciens: Self) -> Self {
        Self {
            vues: self.vues.or(anciens.vues),
            jaime: self.jaime.or(anciens.jaime),
            commentaires: self.commentaires.or(anciens.commentaires),
            partages: self.partages.or(anciens.partages),
            enregistrements: self.enregistrements.or(anciens.enregistrements),
            temps_moyen_s: self.temps_moyen_s.or(anciens.temps_moyen_s),
            partis_avant_3_s: self.partis_avant_3_s.or(anciens.partis_avant_3_s),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Releve {
    pub id: Id,
    /// Quand ces chiffres ont été lus sur le réseau.
    pub le: String,
    pub chiffres: Chiffres,
    #[serde(default)]
    pub par: Auteur,
}

/// Une vidéo sur un réseau. Sans rien dedans, elle quitte la fiche.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Sortie {
    /// null : pas au calendrier.
    #[serde(default)]
    pub prevue_le: Option<String>,
    /// null tant que personne n'a dit qu'elle est en ligne : l'heure prévue passée ne le prouve pas.
    #[serde(default)]
    pub sortie_le: Option<String>,
    /// En `https://` ; vide tant qu'il n'est pas noté.
    #[serde(default)]
    pub lien: String,
    /// Le plus ancien d'abord.
    #[serde(default)]
    pub releves: Vec<Releve>,
}

/// Une sortie dans la liste des vidéos : assez pour le calendrier, l'accueil et les filtres.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SortieVue {
    pub reseau: Reseau,
    pub prevue_le: Option<String>,
    pub sortie_le: Option<String>,
    pub lien: String,
}

/// Une ligne du tableau des chiffres : une vidéo en ligne sur un réseau.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct LigneChiffres {
    pub video: Id,
    pub reseau: Reseau,
    pub sortie_le: String,
    /// null : aucun chiffre noté.
    pub dernier: Option<Releve>,
    /// Mesure par mesure, la dernière valeur notée : un relevé n'en donne pas toujours toutes.
    pub chiffres: Chiffres,
    pub releves: u32,
}
