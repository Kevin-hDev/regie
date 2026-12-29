//! Les sons et les images que l'utilisateur garde pour ses vidéos, avec leur licence et de quoi la prouver.
use crate::{Id, LicenceNotee, Mesures, Reseau};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use ts_rs::TS;

/// La plus récente que Régie sait lire ; `Rayon::version` dit celle à écrire.
pub const VERSION_ELEMENT: u32 = 2;

/// Où l'élément est rangé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Rayon {
    Musique,
    Bruitage,
    /// Enregistrée par l'utilisateur ou pour lui : ni licence ni crédit à noter.
    Voix,
    Image,
}

impl Rayon {
    /// Celle d'une fiche de ce rayon : la version 1.0.0 ne connaît pas les voix.
    pub fn version(self) -> u32 {
        if self == Self::Voix { 2 } else { 1 }
    }
}

/// Inscrit au système de YouTube qui réclame les vidéos où un morceau est reconnu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ContentId {
    Oui,
    Non,
    #[default]
    Inconnu,
}

/// Un fichier qui montre le droit de se servir de l'élément : facture, capture de la page, accord.
/// Rangé dans `bibliotheque/<élément>/preuves/`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Preuve {
    pub id: Id,
    /// Celui que l'utilisateur lui connaît.
    pub nom: String,
    /// Celui qu'il porte dans l'atelier.
    pub fichier: String,
    /// SHA-256 du fichier entier : montre qu'il n'a pas changé depuis son ajout.
    pub empreinte: String,
    pub octets: u64,
    pub ajoutee_le: String,
}

/// Une plainte reçue d'un réseau à cause de cet élément.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Reclamation {
    pub id: Id,
    pub texte: String,
    #[serde(default)]
    pub video: Option<Id>,
    #[serde(default)]
    pub reseau: Option<Reseau>,
    #[serde(default)]
    pub reglee: bool,
    pub cree_le: String,
}

/// `bibliotheque/<id>.json`. Le fichier lui-même est dans `bibliotheque/<id>/` et ne change jamais : un autre fichier est
/// un autre élément.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Element {
    pub version: u32,
    /// Les 40 premiers caractères de `empreinte` : le même fichier ajouté deux fois, ici ou sur un autre ordinateur,
    /// est le même élément.
    pub id: Id,
    pub revision: u32,
    pub rayon: Rayon,
    pub titre: String,
    /// Vide tant qu'il n'est pas noté.
    #[serde(default)]
    pub auteur: String,
    /// La page où il a été trouvé, en `https://` ; vide tant qu'elle n'est pas notée.
    #[serde(default)]
    pub lien: String,
    pub fichier: String,
    /// SHA-256 du fichier entier.
    pub empreinte: String,
    pub octets: u64,
    /// null si FFprobe n'a pas pu le mesurer à l'ajout.
    #[serde(default)]
    pub mesures: Option<Mesures>,
    /// null : licence à compléter.
    #[serde(default)]
    pub licence: Option<LicenceNotee>,
    /// La phrase d'attribution écrite par l'utilisateur ; vide, Régie la prépare.
    #[serde(default)]
    pub credit: String,
    #[serde(default)]
    pub etiquettes: BTreeSet<String>,
    #[serde(default)]
    pub content_id: ContentId,
    #[serde(default)]
    pub preuves: Vec<Preuve>,
    #[serde(default)]
    pub reclamations: Vec<Reclamation>,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Un seul champ à la fois : une action, un nom dans l'historique.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum ChampElement {
    Titre { texte: String },
    Auteur { texte: String },
    Lien { texte: String },
    Credit { texte: String },
    /// D'un rayon de sons à l'autre ; une image reste une image.
    Rayon { rayon: Rayon },
    Etiquettes { etiquettes: BTreeSet<String> },
    Licence { licence: Option<LicenceNotee> },
    ContentId { content_id: ContentId },
}
