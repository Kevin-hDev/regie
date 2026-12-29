//! Ce qui se pose par-dessus les plans : textes, images et sous-titres.
use crate::{Id, Phrase};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Un texte ou une image, à son instant. Leur ordre dans le montage est celui du dessin : le dernier passe devant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Dessus {
    pub id: Id,
    /// Dans le montage.
    pub debut_s: f64,
    pub duree_s: f64,
    /// Écart du centre, en part de la largeur du cadre.
    pub x: f64,
    /// En part de sa hauteur.
    pub y: f64,
    /// En degrés, dans le sens des aiguilles.
    pub rotation: f64,
    pub opacite: f64,
    pub arrivee: Animation,
    pub depart: Animation,
    pub contenu: ContenuDessus,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "sorte", rename_all = "snake_case")]
#[ts(export)]
pub enum ContenuDessus {
    Texte { texte: String, style: StyleTexte },
    /// Une image, ou une vidéo sans son. `depart_s` : dans le média. `largeur` : en part de celle du cadre, la hauteur suit.
    Media { media: Id, depart_s: f64, largeur: f64 },
}

/// Elle dure `ANIMATION_S`, ou la moitié de ce qui s'anime quand c'est plus court.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Animation {
    #[default]
    Aucune,
    Fondu,
    Zoom,
    Glisser,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StyleTexte {
    /// La clé d'une police livrée, ou l'identifiant d'une police de l'utilisateur. Introuvable, le texte s'écrit en Inter.
    pub police: Id,
    pub gras: bool,
    /// En points d'un cadre dont le petit côté en fait `PETIT_COTE`.
    pub taille: f64,
    /// `#rrggbb`, comme celles du contour et du fond.
    pub couleur: String,
    pub contour: Option<ContourTexte>,
    pub fond: Option<FondTexte>,
    pub alignement: Alignement,
    /// Où le texte passe à la ligne, en part de la largeur du cadre.
    pub largeur: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ContourTexte {
    pub couleur: String,
    /// En part de la taille du texte.
    pub epaisseur: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FondTexte {
    pub couleur: String,
    pub opacite: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Alignement {
    Gauche,
    Centre,
    Droite,
}

/// Accrochés à la voix et non au montage : une coupe, un déplacement ou une vitesse les laissent sur les mots qu'on entend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SousTitres {
    /// Le même pour tous.
    pub style: StyleTexte,
    /// Du bas du cadre au bas du texte, en part de la hauteur du cadre.
    pub hauteur: f64,
    /// Chaque mot apparaît quand il se dit.
    pub mot_par_mot: bool,
    /// Au plus une entrée par média. Vide : pas de sous-titres.
    pub medias: Vec<PhrasesMedia>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PhrasesMedia {
    pub media: Id,
    /// En secondes du média, dans l'ordre.
    pub phrases: Vec<Phrase>,
}

impl Default for SousTitres {
    fn default() -> Self {
        let noir = || "#000000".to_owned();
        let style = StyleTexte {
            police: Id::fixe("inter"),
            gras: true,
            taille: 64.0,
            couleur: "#ffffff".to_owned(),
            contour: None,
            fond: Some(FondTexte { couleur: noir(), opacite: 0.6 }),
            alignement: Alignement::Centre,
            largeur: 0.86,
        };
        Self { style, hauteur: 0.18, mot_par_mot: false, medias: Vec::new() }
    }
}
