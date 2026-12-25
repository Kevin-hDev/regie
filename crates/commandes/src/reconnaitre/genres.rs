//! La sorte d'un fichier, d'après son extension.
use regie_formats::Genre;
use std::path::Path;

/// Sans « ts » : dans un dossier de montage, c'est presque toujours du code.
const VIDEOS: [&str; 15] = ["mp4", "mov", "m4v", "mkv", "webm", "avi", "mts", "m2ts", "mpg", "mpeg", "wmv", "flv", "3gp", "mxf", "ogv"];
const SONS: [&str; 10] = ["mp3", "wav", "m4a", "aac", "flac", "ogg", "opus", "aif", "aiff", "wma"];
const IMAGES: [&str; 11] = ["jpg", "jpeg", "png", "webp", "gif", "heic", "heif", "avif", "tif", "tiff", "bmp"];

/// Ce qu'une fenêtre de choix montre pour ce genre ; vide : tous les fichiers.
pub fn extensions(genre: Genre) -> &'static [&'static str] {
    match genre {
        Genre::Video => &VIDEOS,
        Genre::Son => &SONS,
        Genre::Image => &IMAGES,
        Genre::Texte | Genre::Autre => &[],
    }
}

fn parmi(chemin: &Path, extensions: &[&str]) -> bool {
    chemin.extension().and_then(|e| e.to_str()).is_some_and(|e| extensions.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

pub(crate) fn genre(chemin: &Path) -> Genre {
    match chemin {
        c if parmi(c, &VIDEOS) => Genre::Video,
        c if parmi(c, &SONS) => Genre::Son,
        c if parmi(c, &IMAGES) => Genre::Image,
        c if crate::textes::est_texte(c) => Genre::Texte,
        _ => Genre::Autre,
    }
}

/// Une image que la fenêtre sait montrer telle quelle : celles que `regie-medias` sert comme images.
pub(crate) fn affichable(chemin: &Path) -> bool {
    parmi(chemin, &["jpg", "jpeg", "png", "webp", "gif"])
}
