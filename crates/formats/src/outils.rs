//! La boîte à outils : de nouveaux fichiers, à partir de fichiers auxquels elle ne touche pas.
use crate::{Cible, Genre, Travail};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Le volume visé quand l'utilisateur n'en demande pas un autre : celui des réseaux.
pub const LUFS_DEPART: f64 = -14.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Allegement {
    /// L'œil ne voit pas la différence.
    Leger {},
    Moyen {},
    /// Le plus petit fichier encore agréable à regarder.
    Fort {},
    /// Au plus ce poids.
    Taille { octets: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FormatFichier {
    Mp4,
    Mp3,
    Wav,
    M4a,
    Jpg,
    Png,
}

/// Comment une image en largeur remplit un écran de téléphone.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Cadrage {
    /// L'image entière, du noir autour.
    Bandes {},
    /// L'image entière, devant elle-même, agrandie et floue.
    Flou {},
    /// Une partie de l'image. `x` et `y` : le milieu de ce qu'on garde, de 0 (gauche, haut) à 1 ; ramené dans l'image s'il en sort.
    Recadrer { x: f64, y: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Outil {
    /// Une vidéo ou un son.
    Alleger { comment: Allegement },
    /// Une vidéo vers un format de son : son seul est gardé.
    Convertir { vers: FormatFichier },
    /// Une vidéo ou un son, ramené à ce volume.
    Volume { lufs: f64 },
    /// Une vidéo, en 1080 × 1920.
    Vertical { cadrage: Cadrage },
}

/// Ce que chaque force donne, au plus, en octets ; null : le fichier est déjà aussi léger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PoidsPossibles {
    pub leger: Option<u64>,
    pub moyen: Option<u64>,
    pub fort: Option<u64>,
    /// La plus petite taille qu'on puisse demander : en dessous, on ne distingue plus rien.
    pub minimum: u64,
}

/// Un fichier que l'utilisateur montre à la boîte à outils.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FichierExamine {
    pub nom: String,
    /// Une vidéo, un son ou une image : le reste est refusé.
    pub genre: Genre,
    pub octets: u64,
    pub duree_s: Option<f64>,
    pub largeur: Option<u32>,
    pub hauteur: Option<u32>,
    /// Il a une piste de son.
    pub son: bool,
    /// Adresse d'une image de la vidéo, ou de l'image elle-même.
    pub affiche: Option<String>,
    /// null pour une image, et pour un fichier dont on ne sait pas la durée.
    pub poids: Option<PoidsPossibles>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Rangement {
    /// À côté du fichier de départ, qui est dans un dossier suivi par Régie.
    ACote,
    /// Dans `Sorties/`, dans l'atelier.
    Sorties,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Ouvrage {
    pub nom: String,
    pub genre: Genre,
    pub octets: u64,
    pub rangement: Rangement,
}

/// Ce qui a été demandé à la boîte à outils depuis l'ouverture de Régie : un fichier, un outil.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Transformation {
    /// Son identifiant désigne aussi le fichier fabriqué : `Cible::Ouvrage`.
    pub travail: Travail,
    pub fichier: Cible,
    /// Le nom du fichier de départ.
    pub nom: String,
    /// Son poids.
    pub octets: u64,
    pub outil: Outil,
    pub ouvrage: Option<Ouvrage>,
}
