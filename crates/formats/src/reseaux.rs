//! Ce que chaque réseau attend d'une vidéo, lu dans sa documentation à la date écrite ici. Une seule autorité : le contrôle,
//! les comptes neufs et les écrans la lisent tous. Les réseaux changent sans prévenir : l'utilisateur corrige ses comptes.
use regie_langues::dit;
use crate::{Limites, Modele, Reseau, Taille};
use serde::Serialize;
use ts_rs::TS;

const LU_LE: &str = "2026-12-25";
const MINUTE: f64 = 60.0;
const VERTICALE: Taille = Taille { largeur: 1080, hauteur: 1920 };
const HORIZONTALE: Taille = Taille { largeur: 1920, hauteur: 1080 };

/// Une part de l'image couverte par les boutons et les textes du réseau, de 0 à 1 depuis le coin en haut à gauche.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ZoneCachee {
    pub x: f64,
    pub y: f64,
    pub largeur: f64,
    pub hauteur: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ReseauConnu {
    pub reseau: Reseau,
    /// Tels que FFprobe les nomme. Vide : sa documentation ne donne pas de liste fermée, donc rien à contrôler.
    pub codecs_image: Vec<String>,
    pub codecs_son: Vec<String>,
    /// Sur une vidéo verticale. Vide : pas connues.
    pub zones: Vec<ZoneCachee>,
    /// La page lue ; vide pour « autre ».
    pub source: String,
    pub lu_le: String,
    /// Ce qui reste incertain, à montrer tel quel.
    pub reserve: String,
}

/// En points d'une image de 1080 × 1920 : haut, bas, gauche, droite.
fn bords(haut: f64, bas: f64, gauche: f64, droite: f64) -> Vec<ZoneCachee> {
    let milieu = 1920.0 - haut - bas;
    vec![zone(0.0, 0.0, 1080.0, haut), zone(0.0, 1920.0 - bas, 1080.0, bas), zone(0.0, haut, gauche, milieu), zone(1080.0 - droite, haut, droite, milieu)]
}

fn zone(x: f64, y: f64, largeur: f64, hauteur: f64) -> ZoneCachee {
    ZoneCachee { x: x / 1080.0, y: y / 1920.0, largeur: largeur / 1080.0, hauteur: hauteur / 1920.0 }
}

impl Reseau {
    pub const TOUS: [Self; 7] = [Self::Tiktok, Self::Instagram, Self::Youtube, Self::Facebook, Self::Linkedin, Self::X, Self::Autre];

    pub fn connu(self) -> ReseauConnu {
        let (codecs_image, codecs_son, source, reserve): (&[&str], &[&str], &str, &str) = match self {
            Self::Tiktok => (
                &["h264", "hevc", "vp8", "vp9"],
                &[],
                "https://developers.tiktok.com/doc/content-posting-api-media-requirements",
                dit!("10 minutes au plus, mais certains comptes n'ont droit qu'à 3 ou 5. Zones d'après son gabarit pour les publicités : une publication ordinaire en cache moins."),
            ),
            Self::Instagram => (
                &["h264", "hevc"],
                &["aac"],
                "https://developers.facebook.com/docs/instagram-platform/instagram-graph-api/reference/ig-user/media",
                dit!("Zones d'après son guide pour les publicités : une publication ordinaire en cache moins."),
            ),
            Self::Youtube => (
                &[],
                &[],
                "https://support.google.com/youtube/answer/15424877",
                dit!("YouTube accepte presque tous les formats, et conseille H.264 avec AAC. Au-delà de 3 minutes, une vidéo verticale n'est plus un Short. Au-delà de 15 minutes, il faut un compte validé par téléphone. Zones mesurées par des tiers : YouTube n'en publie pas."),
            ),
            Self::Facebook => (
                &["h264", "hevc", "vp9", "av1"],
                &["aac"],
                "https://developers.facebook.com/docs/video-api/guides/reels-publishing",
                dit!("90 secondes pour un Reel envoyé par un autre outil. Depuis l'appli, Facebook a annoncé en 2025 ne plus avoir de limite : à vérifier."),
            ),
            Self::Linkedin => (&[], &[], "https://www.linkedin.com/help/linkedin/answer/a548372", dit!("15 minutes d'après son aide, 30 d'après sa documentation pour développeurs.")),
            Self::X => (&["h264"], &["aac"], "https://docs.x.com/x-api/media/quickstart/best-practices", dit!("2 minutes 20 sans abonnement : à vérifier. Avec un abonnement, la vidéo et le texte peuvent être bien plus longs.")),
            Self::Autre => (&[], &[], "", ""),
        };
        let zones = match self {
            Self::Tiktok => [bords(240.0, 660.0, 120.0, 120.0), vec![zone(900.0, 840.0, 60.0, 420.0)]].concat(),
            Self::Instagram => bords(269.0, 672.0, 65.0, 65.0),
            Self::Youtube => bords(288.0, 672.0, 48.0, 192.0),
            Self::Facebook | Self::Linkedin | Self::X | Self::Autre => Vec::new(),
        };
        let noms = |liste: &[&str]| liste.iter().map(|&n| n.to_owned()).collect();
        let lu_le = if source.is_empty() { "" } else { LU_LE };
        ReseauConnu { reseau: self, codecs_image: noms(codecs_image), codecs_son: noms(codecs_son), zones, source: source.into(), lu_le: lu_le.into(), reserve: reserve.into() }
    }

    /// Ce qu'un compte neuf de ce modèle en attend.
    pub fn limites(self, modele: Modele) -> Limites {
        let taille = match modele {
            Modele::VideoCourte => VERTICALE,
            Modele::VideoLongue | Modele::Podcast => HORIZONTALE,
            Modele::Vide => return Limites::default(),
        };
        let courte = modele == Modele::VideoCourte;
        let (duree_min_s, duree_max_s, legende_max) = match self {
            Self::Tiktok => (None, Some(10.0 * MINUTE), Some(2_200)),
            Self::Instagram => (Some(3.0), Some(15.0 * MINUTE), Some(2_200)),
            Self::Youtube if courte => (None, Some(3.0 * MINUTE), Some(5_000)),
            Self::Youtube => (None, Some(720.0 * MINUTE), Some(5_000)),
            Self::Facebook => (Some(3.0), courte.then_some(90.0), None),
            Self::Linkedin => (Some(3.0), Some(15.0 * MINUTE), Some(3_000)),
            Self::X => (Some(0.5), Some(140.0), Some(280)),
            Self::Autre => (None, None, None),
        };
        Limites { taille: (self != Self::Autre).then_some(taille), duree_min_s, duree_max_s, legende_max }
    }

    /// La longueur d'une légende, comptée comme le réseau la compte.
    pub fn longueur(self, texte: &str) -> usize {
        match self {
            Self::Tiktok => texte.encode_utf16().count(),
            Self::X => texte.split_inclusive(char::is_whitespace).map(pour_x).sum(),
            _ => texte.chars().count(),
        }
    }
}

/// Un lien compte 23, une lettre latine 1, tout le reste 2 (docs.x.com/fundamentals/counting-characters).
/// ponytail: un emoji composé (famille, drapeau) compte ici plus que chez X, jamais moins ; découper les emojis demanderait une brique.
fn pour_x(mot: &str) -> usize {
    const LIEN: usize = 23;
    let nu = mot.trim_end();
    if nu.starts_with("https://") || nu.starts_with("http://") {
        return LIEN + mot[nu.len()..].chars().count();
    }
    let leger = |c: char| matches!(u32::from(c), 0..=4351 | 8192..=8205 | 8208..=8223 | 8242..=8247);
    mot.chars().map(|c| if leger(c) { 1 } else { 2 }).sum()
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chaque_reseau_compte_a_sa_facon() {
        assert_eq!(Reseau::Instagram.longueur("été 🍅"), 5);
        assert_eq!(Reseau::Tiktok.longueur("été 🍅"), 6);
        assert_eq!(Reseau::X.longueur("été 🍅"), 6);
        assert_eq!(Reseau::X.longueur("voir https://exemple.org/une/adresse/bien/trop/longue ici"), 5 + 23 + 4);
    }

    #[test]
    fn les_zones_restent_dans_l_image() {
        for zone in Reseau::TOUS.into_iter().flat_map(|r| r.connu().zones) {
            assert!(zone.x >= 0.0 && zone.y >= 0.0 && zone.x + zone.largeur <= 1.000_001 && zone.y + zone.hauteur <= 1.000_001, "{zone:?}");
        }
    }
}
