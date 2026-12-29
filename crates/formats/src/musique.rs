//! La musique d'une vidéo : ses pistes, leurs morceaux, et ce qu'on en a décidé.
use crate::Id;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChoixMusique {
    #[default]
    AChoisir,
    /// Posée par Régie, d'après `pistes`.
    Ici,
    /// La vidéo est arrivée avec la sienne : Régie refuse d'en poser une seconde.
    DejaDedans,
    /// Elle s'ajoute au moment de publier, dans l'application du réseau et avec son catalogue : Régie n'y touche pas.
    DansLeReseau,
    Sans,
}

/// t en secondes depuis le début de la partie.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PointVolume {
    pub t: f64,
    pub db: f64,
}

/// En dB : le même partout, ou une ligne droite d'un point à l'autre, constante avant le premier et après le dernier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum Volume {
    Constant(f64),
    Points(Vec<PointVolume>),
}

/// Un morceau, ou un bout de morceau, posé sur une piste. `depart_s` se compte dans le morceau d'origine ; tout le reste,
/// dans la vidéo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Partie {
    pub id: Id,
    /// Un élément de la bibliothèque ; dans un montage, un de ses médias.
    pub morceau: Id,
    pub debut_s: f64,
    pub depart_s: f64,
    /// null : jusqu'au bout du morceau, ou de la vidéo.
    pub duree_s: Option<f64>,
    pub vitesse: f64,
    pub garder_hauteur: bool,
    pub volume: Volume,
    pub fondu_debut_s: f64,
    pub fondu_fin_s: f64,
    /// De combien elle baisse sous la voix. Dans un montage seulement, et sur une piste de musique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub baisse_db: Option<f64>,
}

/// Une piste a toujours au moins une partie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Piste {
    pub id: Id,
    /// Haut-parleur éteint : absente de la version finale.
    pub coupee: bool,
    pub parties: Vec<Partie>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct Musique {
    pub choix: ChoixMusique,
    /// Les éléments déjà mélangés à la vidéo, quand `choix` est `deja_dedans`.
    pub deja: BTreeSet<Id>,
    /// Gardées quand on change d'avis.
    pub pistes: Vec<Piste>,
}

impl Musique {
    /// Les éléments de la bibliothèque qui servent, chacun une fois. Une piste coupée compte : on peut la rallumer.
    pub fn elements(&self) -> BTreeSet<&Id> {
        match self.choix {
            ChoixMusique::Ici => self.pistes.iter().flat_map(|p| &p.parties).map(|p| &p.morceau).collect(),
            ChoixMusique::DejaDedans => self.deja.iter().collect(),
            ChoixMusique::AChoisir | ChoixMusique::DansLeReseau | ChoixMusique::Sans => BTreeSet::new(),
        }
    }
}

/// Ce que l'utilisateur vient de faire sur les pistes : le nom de l'action dans l'historique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GesteMusique {
    Ajouter,
    Remplacer,
    Retirer,
    Deplacer,
    Raccourcir,
    Couper,
    Volume,
    Fondu,
    Vitesse,
    Hauteur,
    /// Éteindre ou rallumer le haut-parleur d'une piste.
    Silence,
    /// Volume, vitesse et fondus repris d'une autre vidéo.
    Reprendre,
}
