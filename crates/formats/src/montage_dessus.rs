//! Ce qui se pose par-dessus les plans : textes, images et sous-titres.
use crate::bornes::{ARRONDI_FOND, MARGE_FOND};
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
    Texte { texte: String, style: Box<StyleTexte> },
    /// Une image, ou une vidéo sans son. `depart_s` : dans le média. `largeur` : en part de celle du cadre, la hauteur suit.
    Media { media: Id, depart_s: f64, largeur: f64 },
}

/// Elle dure `ANIMATION_S`, ou la moitié de ce qui s'anime quand c'est plus court. `Lettres` et `Mots` durent selon ce qui est écrit, et ne
/// valent que pour un texte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Animation {
    #[default]
    Aucune,
    Fondu,
    Zoom,
    Glisser,
    /// Une à une, comme à la machine.
    Lettres,
    Mots,
    /// Le flou se lève.
    Flou,
    /// Monte derrière un bord qui le cache encore.
    Monter,
    Descendre,
    /// Se découvre du milieu vers les côtés.
    Ouvrir,
    Tourner,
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
    /// Ce champ et les suivants ne s'écrivent que s'ils servent : l'empreinte d'un montage qui les ignore ne change pas.
    #[serde(default, skip_serializing_if = "neutre")]
    #[ts(as = "Option<bool>", optional)]
    pub majuscules: bool,
    /// Ajouté entre deux lettres, en part de la taille du texte.
    #[serde(default, skip_serializing_if = "neutre")]
    #[ts(as = "Option<f64>", optional)]
    pub interlettrage: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub ombre: Option<OmbreTexte>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub lueur: Option<LueurTexte>,
    /// La couleur du bas de chaque ligne ; `couleur` est alors celle du haut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub degrade: Option<String>,
}

fn neutre<T: Default + PartialEq>(valeur: &T) -> bool {
    *valeur == T::default()
}

/// `flou`, `x` et `y` : en part de la taille du texte ; `y` positif, vers le bas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OmbreTexte {
    pub couleur: String,
    pub opacite: f64,
    pub flou: f64,
    pub x: f64,
    pub y: f64,
}

/// Autour des lettres, comme un néon. `force` de 0 à 1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LueurTexte {
    pub couleur: String,
    pub force: f64,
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
    /// Des coins, en part de la taille du texte.
    #[serde(default = "arrondi", skip_serializing_if = "arrondi_de_depart")]
    #[ts(as = "Option<f64>", optional)]
    pub arrondi: f64,
    /// De chaque côté du texte, en part de sa taille ; la moitié au-dessus et au-dessous.
    #[serde(default = "marge", skip_serializing_if = "marge_de_depart")]
    #[ts(as = "Option<f64>", optional)]
    pub marge: f64,
    /// Un fond par ligne, à sa largeur, au lieu d'un seul derrière tout le texte.
    #[serde(default, skip_serializing_if = "neutre")]
    #[ts(as = "Option<bool>", optional)]
    pub par_ligne: bool,
}

fn arrondi() -> f64 {
    ARRONDI_FOND
}

fn arrondi_de_depart(valeur: &f64) -> bool {
    *valeur == ARRONDI_FOND
}

fn marge() -> f64 {
    MARGE_FOND
}

fn marge_de_depart(valeur: &f64) -> bool {
    *valeur == MARGE_FOND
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
    pub style: StyleSousTitres,
    /// Du bas du cadre au bas du texte, en part de la hauteur du cadre.
    pub hauteur: f64,
    /// Chaque mot apparaît quand il se dit, puis reste.
    pub mot_par_mot: bool,
    /// Au plus une entrée par média. Vide : pas de sous-titres.
    pub medias: Vec<PhrasesMedia>,
}

/// Celui d'un texte, et ce que font les mots pendant qu'ils se disent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StyleSousTitres {
    #[serde(flatten)]
    pub texte: StyleTexte,
    #[serde(default, skip_serializing_if = "neutre")]
    #[ts(as = "Option<AccentMot>", optional)]
    pub accent: AccentMot,
    /// Combien de mots se voient à la fois, au plus. null : toute la phrase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub mots_affiches: Option<u32>,
    /// Les mots arrivent et changent de couleur par un fondu court, au lieu de le faire d'un coup.
    #[serde(default, skip_serializing_if = "neutre")]
    #[ts(as = "Option<bool>", optional)]
    pub fondu_mots: bool,
}

/// Ce qui distingue le mot qui se dit. Au départ, rien.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct AccentMot {
    /// null : celle des autres mots.
    pub couleur: Option<String>,
    /// La couleur d'un cadre derrière lui.
    pub cadre: Option<String>,
    /// Un peu plus grand que les autres.
    pub agrandi: bool,
    /// Les mots déjà dits gardent sa couleur et son cadre, comme au karaoké.
    pub reste: bool,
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
            fond: Some(FondTexte { couleur: noir(), opacite: 0.6, arrondi: ARRONDI_FOND, marge: MARGE_FOND, par_ligne: false }),
            alignement: Alignement::Centre,
            largeur: 0.86,
            majuscules: false,
            interlettrage: 0.0,
            ombre: None,
            lueur: None,
            degrade: None,
        };
        let style = StyleSousTitres { texte: style, accent: AccentMot::default(), mots_affiches: None, fondu_mots: false };
        Self { style, hauteur: 0.18, mot_par_mot: false, medias: Vec::new() }
    }
}
