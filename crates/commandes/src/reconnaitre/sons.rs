//! Le rayon proposé pour un son trouvé dans un dossier : ce que disent les noms, sinon sa taille.
use super::mots::{mots, replier};
use crate::sources::{lignee, Fichier};
use regie_formats::Rayon;

/// En dessous, un son sans nom qui parle est plutôt un bruitage.
const COURT_S: u64 = 10;

fn du_nom(nom: &str) -> Option<Rayon> {
    mots(&replier(nom)).find_map(|mot| match mot {
        "musique" | "musiques" | "music" | "musics" | "bgm" | "soundtrack" | "soundtracks" | "instrumental" | "instrumentals" | "instru" | "instrus" | "chanson" | "chansons" | "song" | "songs" => Some(Rayon::Musique),
        // « effect » vaut aussi pour « sound effect ».
        "bruitage" | "bruitages" | "bruit" | "bruits" | "sfx" | "fx" | "effet" | "effets" | "effect" | "effects" | "foley" => Some(Rayon::Bruitage),
        "voix" | "voice" | "voices" | "voiceover" | "voiceovers" | "narration" | "narrations" | "vo" | "vocal" | "vocals" | "vocaux" => Some(Rayon::Voix),
        _ => None,
    })
}

/// Combien d'octets fait une seconde, à peu près : le mesurer demanderait d'ouvrir chaque fichier.
fn par_seconde(nom: &str) -> u64 {
    match nom.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).as_deref() {
        Some("wav" | "aif" | "aiff") => 176_400,
        Some("flac") => 100_000,
        _ => 24_000,
    }
}

/// `source` : le nom que l'utilisateur a donné au dossier relié.
pub(crate) fn rayon_propose(source: &str, son: &Fichier) -> Rayon {
    let dossiers = lignee(son.parent()).filter_map(|dossier| dossier.rsplit('/').next());
    let trouve = std::iter::once(son.souche()).chain(dossiers).chain([source]).find_map(du_nom);
    trouve.unwrap_or(if son.octets < COURT_S * par_seconde(son.nom()) { Rayon::Bruitage } else { Rayon::Musique })
}

#[cfg(test)]
mod essais {
    use super::*;
    use regie_formats::Genre;

    #[test]
    fn les_noms_puis_la_taille_disent_le_rayon() {
        use Rayon::{Bruitage, Musique, Voix};
        let (court, long) = (100_000, 30_000_000);
        for (chemin, octets, attendu) in [
            ("Musiques/pluie.mp3", court, Musique),
            ("Jardin_BGM_v2.wav", court, Musique),
            ("Music/Sound Effects/porte.wav", long, Bruitage),
            ("SFX/Ambiances/forêt.mp3", long, Bruitage),
            ("bruitages/voix de foule.wav", long, Voix),
            ("Effets/clic.wav", long, Bruitage),
            ("Voix-off/01.wav", long, Voix),
            ("semis-VO.mp3", court, Voix),
            ("narration.m4a", court, Voix),
            ("message vocal.m4a", long, Voix),
            // Des mots entiers : ni « voice », ni « bruit », ni « vo ».
            ("invoice.mp3", long, Musique),
            ("invoice.mp3", court, Bruitage),
            ("ébruiter.mp3", long, Musique),
            ("volcan.mp3", long, Musique),
            // Le même poids : quelques secondes sans compression, plus d'une minute avec.
            ("01.wav", 1_700_000, Bruitage),
            ("01.mp3", 1_700_000, Musique),
            ("01.flac", 1_700_000, Musique),
        ] {
            let son = Fichier { chemin: chemin.into(), genre: Genre::Son, octets, modifie: std::time::UNIX_EPOCH, nuage: false };
            assert_eq!(rayon_propose("Potager", &son), attendu, "{chemin}");
        }
        let nu = Fichier { chemin: "01.mp3".into(), genre: Genre::Son, octets: 1, modifie: std::time::UNIX_EPOCH, nuage: false };
        assert_eq!(rayon_propose("Mes musiques", &nu), Musique);
    }
}
