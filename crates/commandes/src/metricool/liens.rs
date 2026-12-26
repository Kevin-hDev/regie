//! Le même lien s'écrit de plusieurs façons : seul le numéro de la vidéo sur son réseau les départage.
use regie_formats::bornes::LIEN_CARACTERES;
use regie_formats::Reseau;

const NUMERO_CARACTERES: usize = 64;

/// Vide si ce n'est pas un lien que Régie sait garder.
pub(super) fn propre(lien: &str) -> String {
    let lien = lien.trim();
    // TikTok y colle de quoi suivre les visites, YouTube y met le numéro de la vidéo.
    let lien = if numero_youtube(lien).is_some() { lien } else { lien.split(['?', '#']).next().unwrap_or_default() };
    let tient = lien.strip_prefix("https://").is_some_and(|suite| !suite.is_empty()) && lien.chars().count() <= LIEN_CARACTERES && !lien.chars().any(|c| c.is_whitespace() || c.is_control());
    if tient { lien.to_owned() } else { String::new() }
}

/// Le numéro de la vidéo, ou le lien lui-même quand Régie ne connaît pas sa forme. None : pas de lien.
pub(super) fn numero(reseau: Reseau, lien: &str) -> Option<String> {
    let lien = propre(lien);
    let entier = || lien.trim_end_matches('/').to_ascii_lowercase();
    let trouve = match reseau {
        Reseau::Instagram => apres(&lien, &["reel", "reels", "p", "tv"]),
        Reseau::Tiktok => apres(&lien, &["video", "photo"]),
        Reseau::Youtube => numero_youtube(&lien),
        _ => None,
    };
    (!lien.is_empty()).then(|| trouve.unwrap_or_else(entier))
}

fn valable(numero: &str) -> Option<String> {
    (!numero.is_empty() && numero.len() <= NUMERO_CARACTERES && numero.bytes().all(|o| o.is_ascii_alphanumeric() || o == b'-' || o == b'_')).then(|| numero.to_owned())
}

/// Le morceau du chemin qui suit l'un de ces mots.
fn apres(lien: &str, mots: &[&str]) -> Option<String> {
    let chemin = lien.strip_prefix("https://")?.split(['?', '#']).next()?;
    let mut morceaux = chemin.split('/').skip(1);
    morceaux.find(|morceau| mots.contains(morceau))?;
    valable(morceaux.next()?)
}

fn numero_youtube(lien: &str) -> Option<String> {
    let suite = lien.strip_prefix("https://")?;
    let hote = suite.split(['/', '?']).next()?;
    if hote == "youtu.be" {
        return valable(suite.split(['/', '?']).nth(1)?);
    }
    if hote != "youtube.com" && !hote.ends_with(".youtube.com") {
        return None;
    }
    apres(lien, &["shorts", "live"]).or_else(|| valable(suite.split_once('?')?.1.split(['&', '#']).find_map(|q| q.strip_prefix("v="))?))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_meme_video_a_un_seul_numero() {
        let memes = [
            (Reseau::Instagram, "https://www.instagram.com/reel/AbC_1-2/", "https://instagram.com/moi/p/AbC_1-2?igsh=x", "AbC_1-2"),
            (Reseau::Tiktok, "https://www.tiktok.com/@moi/video/7400?utm_source=x", "https://www.tiktok.com/@moi/video/7400", "7400"),
            (Reseau::Youtube, "https://youtube.com/shorts/aB-9_z", "https://www.youtube.com/watch?t=2&v=aB-9_z", "aB-9_z"),
            (Reseau::Youtube, "https://youtu.be/aB-9_z?si=1", "https://www.youtube.com/watch?v=aB-9_z", "aB-9_z"),
            (Reseau::Facebook, "https://facebook.com/Moi/1/", "https://facebook.com/moi/1?ref=x", "https://facebook.com/moi/1"),
        ];
        for (reseau, un, autre, numero_attendu) in memes {
            assert_eq!(numero(reseau, un).as_deref(), Some(numero_attendu), "{un}");
            assert_eq!(numero(reseau, un), numero(reseau, autre), "{autre}");
        }
        assert_eq!(propre("https://www.tiktok.com/@moi/video/7400?utm_source=x"), "https://www.tiktok.com/@moi/video/7400");
        assert_eq!(propre("https://www.youtube.com/watch?v=a"), "https://www.youtube.com/watch?v=a");
        for refuse in ["", "http://instagram.com/reel/a/", "javascript:alert(1)", "https://a b"] {
            assert_eq!((propre(refuse).as_str(), numero(Reseau::Instagram, refuse)), ("", None), "{refuse}");
        }
    }
}
