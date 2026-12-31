//! La vidéo qu'on fabrique d'après un montage : ses tailles, son poids, et ce que la page reçoit pour en dessiner les images.
use crate::{Id, Montage, Proportions};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Le petit côté de l'image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum TailleExport {
    #[serde(rename = "720p")]
    P720,
    #[serde(rename = "1080p")]
    P1080,
    #[serde(rename = "4k")]
    P2160,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum QualiteExport {
    Legere,
    Conseillee,
    Elevee,
}

/// Ce que l'export écrit : la vidéo du montage, ou seulement ce qu'on y entend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FormatExport {
    #[default]
    Video,
    M4a,
    Wav,
}

/// Au-delà, une vidéo compte comme rapide : il lui faut moitié plus de débit.
pub const IMAGES_LENTES: u32 = 30;

impl TailleExport {
    pub const TOUTES: [Self; 3] = [Self::P720, Self::P1080, Self::P2160];

    pub fn cote(self) -> u32 {
        match self {
            Self::P720 => 720,
            Self::P1080 => 1_080,
            Self::P2160 => 2_160,
        }
    }

    /// Largeur et hauteur. Des côtés pairs, et une largeur multiple de 4 : la page range alors ses images sans vide entre les lignes.
    pub fn cadre(self, proportions: Proportions) -> (u32, u32) {
        proportions.cadre(self.cote())
    }

    /// En bits par seconde.
    pub fn debit(self, qualite: QualiteExport, images_par_s: u32) -> u32 {
        let en_1080p = match qualite {
            QualiteExport::Legere => 8_000_000,
            QualiteExport::Conseillee => 16_000_000,
            QualiteExport::Elevee => 24_000_000,
        };
        let lente = match self {
            Self::P720 => en_1080p / 2,
            Self::P1080 => en_1080p,
            Self::P2160 => en_1080p * 3,
        };
        if images_par_s > IMAGES_LENTES { lente / 2 * 3 } else { lente }
    }

    /// Le niveau de H.264 que cette taille demande, écrit comme WebCodecs l'attend.
    pub fn codec(self, images_par_s: u32) -> &'static str {
        match (self, images_par_s > IMAGES_LENTES) {
            (Self::P720, _) | (Self::P1080, false) => "avc1.640028",
            (Self::P1080, true) => "avc1.64002A",
            (Self::P2160, false) => "avc1.640033",
            (Self::P2160, true) => "avc1.640034",
        }
    }
}

impl Proportions {
    /// Largeur et hauteur d'une image de ce petit côté.
    pub fn cadre(self, cote: u32) -> (u32, u32) {
        match self {
            Self::Vertical => (cote, cote / 9 * 16),
            Self::Portrait => (cote, cote / 4 * 5),
            Self::Carre => (cote, cote),
            Self::Horizontal => (cote / 9 * 16, cote),
        }
    }
}

impl QualiteExport {
    pub const TOUTES: [Self; 3] = [Self::Legere, Self::Conseillee, Self::Elevee];
}

/// De quoi dessiner toutes les images, et comment les coder.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ExportEnCours {
    /// Tel qu'il était au départ : ce que l'utilisateur change ensuite n'entre pas dans cet export.
    pub montage: Montage,
    /// Adresses de média : l'original, ou sa copie pleine taille.
    pub medias: BTreeMap<Id, String>,
    pub largeur: u32,
    pub hauteur: u32,
    pub images_par_s: u32,
    pub images: u32,
    /// En bits par seconde.
    pub debit: u32,
    pub codec: String,
    /// Des images pour une IA, à ces instants, au lieu d'une vidéo : `images` les compte, `debit` et `codec` ne servent pas.
    pub instants: Option<Vec<f64>>,
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_taille_est_paire_et_sa_largeur_se_divise_par_quatre() {
        use Proportions::{Carre, Horizontal, Portrait, Vertical};
        assert_eq!([Vertical, Portrait, Carre, Horizontal].map(|p| TailleExport::P1080.cadre(p)), [(1080, 1920), (1080, 1350), (1080, 1080), (1920, 1080)]);
        assert_eq!([Vertical, Horizontal].map(|p| TailleExport::P2160.cadre(p)), [(2160, 3840), (3840, 2160)]);
        assert_eq!(TailleExport::P720.cadre(Vertical), (720, 1280));
        for (largeur, hauteur) in TailleExport::TOUTES.iter().flat_map(|t| [Vertical, Portrait, Carre, Horizontal].map(|p| t.cadre(p))) {
            assert!(largeur % 4 == 0 && hauteur % 2 == 0, "{largeur}x{hauteur}");
        }
    }

    #[test]
    fn le_debit_suit_la_taille_la_qualite_et_la_cadence() {
        let tous = |qualite, images| TailleExport::TOUTES.map(|t| t.debit(qualite, images) / 1_000_000);
        assert_eq!(tous(QualiteExport::Legere, 24), [4, 8, 24]);
        assert_eq!(tous(QualiteExport::Conseillee, 30), [8, 16, 48]);
        assert_eq!(tous(QualiteExport::Elevee, 60), [18, 36, 108]);
        assert_eq!([30, 50].map(|i| TailleExport::P1080.codec(i)), ["avc1.640028", "avc1.64002A"]);
        assert_eq!([25, 60].map(|i| TailleExport::P2160.codec(i)), ["avc1.640033", "avc1.640034"]);
    }
}
