//! Ce qui change l'image d'un plan : son mouvement, ses couleurs, et le passage au plan suivant.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'image grossit ou rapetisse d'un bout à l'autre du plan, en plus de son zoom.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Mouvement {
    pub de: f64,
    pub a: f64,
}

/// De -1 à 1 ; 0 ne change rien.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Couleurs {
    pub lumiere: f64,
    pub contraste: f64,
    pub saturation: f64,
}

/// Vers le plan suivant, à cheval sur la coupe : la durée du montage ne change pas. Elle ne dépasse jamais la durée d'un des deux
/// plans, et se raccourcit d'elle-même. Un plan qui n'a plus d'images au bord en garde la dernière.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Transition {
    pub sorte: SorteTransition,
    pub duree_s: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SorteTransition {
    Fondu,
    FonduNoir,
    FonduBlanc,
    Glisser,
    PousserHaut,
    PousserBas,
    Volet,
    Zoom,
    Flou,
    Cercle,
    FileGauche,
    FileDroite,
    FileHaut,
    FileBas,
    Rotation,
    ZoomFile,
    ZoomArriere,
    Tourbillon,
    Secousse,
    Flash,
    FlashPhoto,
    Surexposition,
    Fuite,
    Brulure,
    Eblouissement,
    Glitch,
    Decalage,
    Pixels,
    Mosaique,
    Neige,
    Balayage,
    Onde,
    Coeur,
    Etoile,
    Triangle,
    Losanges,
    Points,
    Hexagones,
    Damier,
    Stores,
    Horloge,
    Cube,
    Carte,
    Porte,
    Page,
    Pli,
    Encre,
    Papier,
    Vent,
    Goutte,
    Dissolution,
}
