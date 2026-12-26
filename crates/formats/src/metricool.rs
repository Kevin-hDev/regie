//! Metricool connecté : ce que Régie y lit, ce qu'elle en garde, et ce qu'elle demande. Elle n'y change jamais rien.
use crate::{Chiffres, Id, Reseau, Sortie};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

pub const VERSION_METRICOOL: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EtatPublication {
    Programmee,
    EnLigne,
    /// L'heure est venue, et Metricool n'a pas pu la mettre en ligne.
    Echouee,
}

/// Une publication sur l'un de ses réseaux.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PublicationReseau {
    pub etat: EtatPublication,
    /// Vide tant qu'elle n'est pas en ligne.
    #[serde(default)]
    pub lien: String,
    /// null : Metricool ne les donne pas encore.
    #[serde(default)]
    pub chiffres: Option<Chiffres>,
}

/// Une publication telle que Metricool la rend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicationLue {
    pub le: String,
    #[serde(default)]
    pub titre: String,
    #[serde(default)]
    pub texte: String,
    pub reseaux: BTreeMap<Reseau, PublicationReseau>,
}

/// La vidéo d'une publication.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reliee {
    pub video: Id,
    /// Les sorties que ce lien a changées, telles qu'elles étaient avant, sans leurs relevés. Revenues toutes, l'utilisateur a annulé le lien.
    #[serde(default)]
    pub avant: BTreeMap<Reseau, Sortie>,
}

/// Le fichier `metricool.json` de cet ordinateur : la dernière lecture, et ce que l'utilisateur en a dit. La connexion n'y est pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CopieMetricool {
    pub version: u32,
    /// null : connecté, pas encore lu ; `publications` date alors de la connexion d'avant.
    #[serde(default)]
    pub lu_le: Option<String>,
    /// Par le numéro de la publication.
    #[serde(default)]
    pub publications: BTreeMap<String, PublicationLue>,
    /// À quelle vidéo chacune a été reliée. La fiche de la vidéo fait foi : si la sortie n'y est plus, le lien est défait.
    #[serde(default)]
    pub reliees: BTreeMap<String, Reliee>,
    /// L'utilisateur ne veut plus les voir : pas une vidéo de Régie, ou un échec dont il s'est occupé. Reliée et partie ailleurs, elle le reste.
    #[serde(default)]
    pub ecartees: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PublicationVue {
    /// Son numéro, pour la relier.
    pub publication: String,
    pub le: String,
    /// Son titre ou le début de son texte.
    pub texte: String,
    pub reseaux: BTreeMap<Reseau, PublicationReseau>,
    /// Sa vidéo dans `pas_parties` ; dans `a_relier`, celle que Régie propose parce qu'elle sort au même moment.
    pub video: Option<Id>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MetricoolVu {
    /// Cet ordinateur sait ouvrir un navigateur et garder la connexion.
    pub possible: bool,
    pub connecte: bool,
    /// null : jamais lu.
    pub lu_le: Option<String>,
    /// Régie ne sait pas quelle vidéo c'est. La plus récente d'abord.
    pub a_relier: Vec<PublicationVue>,
    /// Que Metricool n'a pas pu mettre en ligne, depuis un mois.
    pub pas_parties: Vec<PublicationVue>,
    /// Celles que l'utilisateur a mises de côté.
    pub ecartees: u32,
}

/// Une lecture, et ce qu'elle a changé.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MetricoolLu {
    pub metricool: MetricoolVu,
    /// Les vidéos dont la fiche a changé.
    pub videos: u32,
    /// De quoi tout annuler d'un coup. null : rien n'a changé.
    pub action: Option<Id>,
}
