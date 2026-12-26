//! Ce que le nom d'un dossier dit de ce qu'il contient.
use super::mots::{mots, replier};

/// Les morceaux d'une même vidéo : un dossier de ce nom n'en est pas une à lui seul.
const PARTIES: &[&str] = &[
    "publication", "publications", "final", "finale", "finales", "master", "export", "exports", "rendu", "rendus", "render", "renders", "output", "outputs", "sortie", "sorties",
    "rush", "rushs", "rushes", "brut", "bruts", "raw", "footage", "dcim", "source", "sources", "proxy", "proxies", "prise", "prises", "take", "takes", "scene", "scenes", "plan", "plans", "roll", "broll",
    "montage", "montages", "edit", "edits", "projet", "projets", "project", "projects", "clip", "clips", "video", "videos", "film", "films", "short", "shorts", "reel", "reels",
    "script", "scripts", "texte", "textes", "legende", "legendes", "caption", "captions", "titres", "soustitres", "subtitle", "subtitles", "srt",
    "voix", "voice", "voiceover", "vo", "son", "sons", "audio", "audios", "sound", "sounds", "musique", "musiques", "music", "bruitage", "bruitages", "sfx", "piste", "pistes",
    "image", "images", "photo", "photos", "visuel", "visuels", "graphique", "graphiques", "couverture", "couvertures", "cover", "covers", "miniature", "miniatures", "vignette", "vignettes", "thumbnail", "thumbnails",
    "asset", "assets", "media", "medias", "element", "elements", "ressource", "ressources", "resource", "resources", "public", "commun", "src", "code", "maquette", "maquettes",
    "controle", "controles", "essai", "essais", "test", "tests", "brouillon", "brouillons", "draft", "drafts", "version", "versions", "v", "archive", "archives", "ancien", "anciens", "old", "backup", "sauvegarde", "sauvegardes",
    "jour", "day", "temp", "tmp", "cache",
];
/// Ceux qui, au pluriel, rangent aussi bien des vidéos entières : « Vidéos/Le lac », « Projets/Le lac ».
const CONTENANTS: &[&str] = &["videos", "projets", "projects", "films", "clips", "shorts", "reels", "montages", "archives", "publications", "exports"];
/// Suivis d'un numéro, ils nomment une vidéo : « Vidéo 1 », « Projet 3 ».
const NUMEROTES: &[&str] = &["video", "film", "projet", "project", "montage", "short", "reel", "clip"];
const SANS_TITRE: &[&str] = &["v", "film", "projet", "project", "short", "reel"];
const RUSHS: &[&str] = &["rush", "rushs", "rushes", "brut", "bruts", "raw", "footage", "dcim", "proxy", "proxies", "prise", "prises", "take", "takes", "roll", "broll"];
const LIAISONS: &[&str] = &["et", "de", "du", "des", "la", "le", "les", "l", "d", "a", "off", "and", "the", "of", "b", "sous", "mes", "nos", "my"];
const MOIS: &[&str] = &[
    "janvier", "fevrier", "mars", "avril", "mai", "juin", "juillet", "aout", "septembre", "octobre", "novembre", "decembre", "january", "february", "march", "april", "may", "june", "july", "august",
    "september", "october", "november", "december", "jan", "fev", "feb", "avr", "apr", "juil", "jul", "sept", "sep", "oct", "nov", "dec",
];

fn tous_dans(nom: &str, liste: &[&str]) -> bool {
    let plie = replier(nom);
    let mut utiles = mots(&plie).filter(|m| !LIAISONS.contains(m)).peekable();
    utiles.peek().is_some() && utiles.all(|m| liste.contains(&m))
}

pub(crate) fn est_une_partie(nom: &str) -> bool {
    let numerote = nom.ends_with(|c: char| c.is_ascii_digit()) && tous_dans(nom, NUMEROTES);
    tous_dans(nom, PARTIES) && !numerote
}

/// Un dossier par sorte de fichier (« Exports », « Musiques ») : là où l'on range des vidéos, il n'en est pas une.
/// « v3 » ou « Film », dans une vidéo, en sont un morceau ; posés seuls, ce sont des vidéos sans vrai titre.
pub(crate) fn range_une_sorte(nom: &str) -> bool {
    est_une_partie(nom) && !nom.ends_with(|c: char| c.is_ascii_digit()) && !tous_dans(nom, SANS_TITRE)
}

pub(crate) fn est_un_contenant(nom: &str) -> bool {
    tous_dans(nom, CONTENANTS)
}

pub(crate) fn est_un_dossier_de_rushs(nom: &str) -> bool {
    tous_dans(nom, RUSHS)
}

/// Une année ou un mois range des vidéos : « 2026 », « 2026-11 », « Novembre 2026 », ou « 11 » dans « 2026 ».
/// Un jour précis non : c'est souvent celui du tournage d'une vidéo.
pub(crate) fn est_une_periode(nom: &str, dessus: &str) -> bool {
    let plie = replier(nom);
    let nombres: Vec<&str> = plie.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty()).collect();
    let annee = |n: &&str| n.len() == 4 && (n.starts_with("19") || n.starts_with("20"));
    let mois = |n: &&str| n.len() <= 2 && n.parse::<u8>().is_ok_and(|m| (1..=12).contains(&m));
    let lettres = mots(&plie).count();
    if lettres > 0 {
        return lettres == 1 && mots(&plie).all(|m| MOIS.contains(&m)) && nombres.len() <= 2 && nombres.iter().all(|n| annee(n) || mois(n));
    }
    match nombres.as_slice() {
        [seul] => annee(seul) || mois(seul) && !dessus.is_empty() && est_une_periode(dessus, ""),
        [un, deux] => annee(un) && mois(deux) || mois(un) && annee(deux),
        _ => false,
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_morceau_de_video_se_reconnait_a_son_nom() {
        for nom in ["Publication", "01_rushs", "4 Voix et sons", "RUSHES", "v2", "Vidéos", "B-roll", "Images", "Sous-titres"] {
            assert!(est_une_partie(nom), "{nom}");
        }
        for nom in ["Le lac", "Vidéo 1", "Projet-3", "2026-12-01 montage du chalet", "Cuisine", "2026", "42", ""] {
            assert!(!est_une_partie(nom), "{nom}");
        }
        assert!(est_un_contenant("Mes vidéos") && est_un_contenant("Projets 2026") && !est_un_contenant("Images"));
        assert!(est_un_dossier_de_rushs("Rushs") && !est_un_dossier_de_rushs("Exports"));
    }

    #[test]
    fn une_periode_range_un_jour_non() {
        for (nom, dessus) in [("2026", ""), ("2026-11", ""), ("11.2026", ""), ("Novembre", ""), ("11 - Novembre 2026", ""), ("Décembre 2026", ""), ("11", "2026")] {
            assert!(est_une_periode(nom, dessus), "{nom}");
        }
        for (nom, dessus) in [("2026-11-04", ""), ("20261104", ""), ("11", ""), ("11", "Voyage"), ("Mars attaque", ""), ("Le lac 2026", ""), ("", "")] {
            assert!(!est_une_periode(nom, dessus), "{nom}");
        }
    }
}
