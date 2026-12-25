//! Deviner à quoi sert chaque fichier d'une vidéo. Le même dossier donne toujours le même résultat.
mod genres;
mod mots;
mod titres;

pub use genres::extensions;
pub(crate) use genres::{affichable, genre};
pub(crate) use mots::{compose, plier};
pub(crate) use titres::titre;

use crate::sources::Fichier;
use mots::rang;
use regie_formats::{Genre, Role};
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Du plus sûr au moins sûr : « film final » passe avant « export v3 ».
const FINALE: &[&[&str]] = &[&["final", "finale", "vfinal", "vfinale", "definitif", "definitive"], &["master"], &["export", "exporte", "rendu"]];
const COUVERTURE: &[&[&str]] = &[&["couverture", "cover"], &["thumbnail", "thumb", "miniature", "vignette"]];
const LEGENDE: &[&[&str]] = &[&["legende", "legendes"], &["caption", "captions", "description"]];
const SCRIPT: &[&[&str]] = &[&["script"], &["texte", "voix"]];

/// Le mieux nommé ; à égalité le plus récent, puis le premier par ordre de chemin.
fn nomme<'a>(fichiers: &[&'a Fichier], reconnus: &[&[&str]]) -> Option<&'a Fichier> {
    let classes = fichiers.iter().filter_map(|f| Some((rang(f.souche(), reconnus)?, Reverse(f.modifie), f.chemin.as_str(), *f)));
    classes.min_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2))).map(|c| c.3)
}

fn unique<'a>(fichiers: &[&'a Fichier]) -> Option<&'a Fichier> {
    match fichiers {
        [seul] => Some(seul),
        _ => None,
    }
}

/// Les rôles dans un dossier qui est une vidéo. Un son ne se regarde que s'il n'y a pas de vidéo.
pub(crate) fn roles<'a>(fichiers: &[&'a Fichier]) -> BTreeMap<Role, &'a Fichier> {
    let de = |genre| fichiers.iter().copied().filter(|f| f.genre == genre).collect::<Vec<_>>();
    let (videos, images, textes) = (de(Genre::Video), de(Genre::Image), de(Genre::Texte));
    let medias = if videos.is_empty() { de(Genre::Son) } else { videos };
    let finale = nomme(&medias, FINALE);
    let recente = medias.iter().copied().min_by_key(|f| (Reverse(f.modifie), f.chemin.as_str()));
    let legende = nomme(&textes, LEGENDE);
    let sans_legende: Vec<_> = textes.iter().copied().filter(|t| rang(t.souche(), LEGENDE).is_none()).collect();
    let trouves = [
        (Role::Regarder, finale.or(recente)),
        (Role::Finale, finale),
        (Role::Couverture, nomme(&images, COUVERTURE).or_else(|| unique(&images))),
        (Role::Script, nomme(&sans_legende, SCRIPT).or_else(|| unique(&textes).filter(|_| legende.is_none()))),
        (Role::Legende, legende),
    ];
    trouves.into_iter().filter_map(|(role, fichier)| Some((role, fichier?))).collect()
}
