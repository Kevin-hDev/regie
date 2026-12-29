//! Un montage tel que la page le reçoit : ce qui est écrit, et de quoi le lire et l'écouter.
use crate::{EtatFichier, Id, Montage};
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MontageChange {
    /// null : rien n'a changé, il n'y a rien à annuler.
    pub action: Option<Id>,
    pub revision: u64,
    pub modifie_le: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum MontageLu {
    Aucun {},
    Ouvert { vu: Box<MontageVu> },
    /// `sauvegarde` : la dernière où il se lit, que `ReprendreMontage` rendrait ; null : il repartirait de la vidéo.
    Illisible { sauvegarde: Option<String> },
    TropRecent {},
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MontageVu {
    pub montage: Montage,
    pub medias: BTreeMap<Id, MediaVu>,
    pub sons: Vec<SonVu>,
    /// Les passages parlés, [début, fin] en secondes.
    pub voix: Vec<(f64, f64)>,
    /// Médias dont les copies manquent encore.
    pub a_preparer: u32,
    /// Écrit par une Régie plus récente : on le regarde sans y toucher.
    pub lecture_seule: bool,
}

/// Adresses de média. `original` est vide quand la page ne doit pas le lire elle-même : HDR, ou format qu'elle ne connaît pas.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MediaVu {
    pub fichier: EtatFichier,
    pub legere: Option<String>,
    pub original: Option<String>,
    pub bande: Option<Bande>,
    pub panne: Option<String>,
}

/// Des images du film en une seule, rangées en lignes : une toutes les `pas_s` secondes.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Bande {
    pub adresse: String,
    pub pas_s: f64,
    pub colonnes: u32,
    pub nombre: u32,
    /// D'une image.
    pub largeur: u32,
    pub hauteur: u32,
}

/// Le son d'un média, prêt à jouer à une vitesse.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SonVu {
    pub media: Id,
    pub vitesse: f64,
    pub garder_hauteur: bool,
    pub adresse: String,
    /// Celle de son volume au fil du temps.
    pub niveaux: String,
}

/// Une prise de voix qui s'enregistre. La page envoie ce que le micro rend, morceau après morceau, à `adresse` suivie de
/// « ?p= » et de la place du morceau dans le fichier.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PriseEnCours {
    pub prise: Id,
    pub adresse: String,
}
