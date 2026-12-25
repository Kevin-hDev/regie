//! Le nom de ce qu'on fabrique, et la façon de reconnaître ensuite qu'un fichier a été fabriqué ici.
use crate::noms::raccourcir;
use crate::reconnaitre::compose;
use regie_formats::{FormatFichier, Genre, Outil};

/// La seule liste : ce qu'on écrit dans un nom est ce qu'on reconnaît.
const ALLEGE: &str = "allégé";
const CONVERTI: &str = "converti";
const VERTICAL: &str = "vertical";
const VOLUME: &str = "volume réglé";
const MOTS: [&str; 4] = [ALLEGE, CONVERTI, VERTICAL, VOLUME];
/// Il reste de quoi ajouter un mot, un numéro et l'extension sous les 255 octets d'un nom.
const SOUCHE_OCTETS: usize = 200;

pub(super) fn extension(format: FormatFichier) -> &'static str {
    match format {
        FormatFichier::Mp4 => "mp4",
        FormatFichier::Mp3 => "mp3",
        FormatFichier::Wav => "wav",
        FormatFichier::M4a => "m4a",
        FormatFichier::Jpg => "jpg",
        FormatFichier::Png => "png",
    }
}

/// Avec son extension.
pub(super) fn nom(souche: &str, outil: Outil, depart: Genre) -> String {
    let media = if depart == Genre::Son { "m4a" } else { "mp4" };
    let (mot, extension) = match outil {
        Outil::Alleger { .. } => (Some(ALLEGE), media),
        Outil::Volume { .. } => (Some(VOLUME), media),
        Outil::Vertical { .. } => (Some(VERTICAL), "mp4"),
        // Tirer le son d'une vidéo change de genre : on ne le prendra pas pour elle. Le reste, sans le mot, passerait pour un original.
        Outil::Convertir { vers } => ((depart != Genre::Video || vers == FormatFichier::Mp4).then_some(CONVERTI), extension(vers)),
    };
    let souche = souche.trim_start_matches('.');
    // Le même outil repassé ne redit pas son mot : « voix converti », pas « voix converti converti ».
    let souche = mot.and_then(|mot| sans_le_mot(souche, mot)).unwrap_or(souche);
    let souche = raccourcir(souche, SOUCHE_OCTETS);
    match mot {
        Some(mot) => format!("{souche} {mot}.{extension}"),
        None => format!("{souche}.{extension}"),
    }
}

/// Ce qui précède le mot, et le numéro qui le suit parfois : « 2 » et plus, celui qui évite d'écraser. Rien si le nom ne finit pas ainsi.
fn sans_le_mot<'a>(souche: &'a str, mot: &str) -> Option<&'a str> {
    let sans_numero = souche.rsplit_once(' ').filter(|(_, n)| n.parse::<u32>().is_ok_and(|n| n >= 2)).map_or(souche, |(avant, _)| avant);
    sans_numero.strip_suffix(mot)?.strip_suffix(' ').filter(|avant| !avant.is_empty())
}

/// La souche de départ d'un nom que la boîte à outils a donné, en minuscules ; rien s'il n'en vient pas.
pub(crate) fn origine(souche: &str) -> Option<String> {
    let plie = compose(souche).to_lowercase();
    let mut reste = plie.as_str();
    while let Some(avant) = MOTS.iter().find_map(|mot| sans_le_mot(reste, mot)) {
        reste = avant;
    }
    (reste != plie).then(|| reste.to_owned())
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_meme_outil_repasse_ne_redit_pas_son_mot() {
        let converti = |souche| nom(souche, Outil::Convertir { vers: FormatFichier::Mp3 }, Genre::Son);
        for (souche, attendu) in [("voix", "voix converti.mp3"), ("voix converti", "voix converti.mp3"), ("voix converti 2", "voix converti.mp3"), ("voix allégé", "voix allégé converti.mp3"), ("converti", "converti converti.mp3")] {
            assert_eq!(converti(souche), attendu, "{souche}");
        }
    }

    #[test]
    fn un_nom_produit_redonne_sa_souche_et_les_autres_rien() {
        for (souche, attendu) in [("film allégé", Some("film")), ("Film Allégé 2", Some("film")), ("film allégé vertical", Some("film")), ("film volume réglé 3", Some("film")), ("film alle\u{301}ge\u{301}", Some("film"))] {
            assert_eq!(origine(souche).as_deref(), attendu, "{souche}");
        }
        for souche in ["allégé", "film 2", "film 1 allégé 1", "filmallégé", "film allégé fini", ""] {
            assert_eq!(origine(souche), None, "{souche}");
        }
    }
}
