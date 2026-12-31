//! Deviner à quoi sert chaque fichier d'une vidéo. Le même dossier donne toujours le même résultat.
mod dossiers;
mod genres;
mod mots;
mod sons;
mod titres;

pub(crate) use dossiers::{est_un_contenant, est_un_dossier_de_rushs, est_une_partie, est_une_periode, range_une_sorte};
pub use genres::extensions;
pub(crate) use genres::{affichable, genre};
pub(crate) use mots::{compose, plier};
pub(crate) use sons::rayon_propose;
pub(crate) use titres::titre;

use crate::outils::origine;
use crate::sources::Fichier;
use mots::rang;
use regie_formats::{Genre, Role};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};

/// Du plus sûr au moins sûr : « film final » passe avant « export v3 ».
const FINALE: &[&[&str]] = &[&["publication", "publications"], &["final", "finale", "vfinal", "vfinale", "definitif", "definitive"], &["master"], &["export", "exporte", "exports", "rendu", "rendus"]];
const COUVERTURE: &[&[&str]] = &[&["couverture", "cover", "couvertures", "covers"], &["thumbnail", "thumb", "miniature", "vignette", "thumbnails", "miniatures", "vignettes"]];
const LEGENDE: &[&[&str]] = &[&["legende", "legendes"], &["caption", "captions", "description"]];
const SCRIPT: &[&[&str]] = &[&["script", "scripts"], &["texte", "voix", "textes"]];

/// Le dossier où est rangé un fichier, dans celui de sa vidéo ; vide s'il y est posé directement.
fn sous_dossier<'a>(fichier: &'a Fichier, dossier: &str) -> &'a str {
    let parent = fichier.parent();
    if parent == dossier { "" } else { parent.rsplit('/').next().unwrap_or(parent) }
}

/// Un script, une légende ou une couverture, d'après son nom.
pub(crate) fn designe_une_piece(fichier: &Fichier) -> bool {
    let connus: &[&[&[&str]]] = match fichier.genre {
        Genre::Texte => &[SCRIPT, LEGENDE],
        Genre::Image => &[COUVERTURE],
        _ => &[],
    };
    connus.iter().any(|groupes| rang(fichier.souche(), groupes).is_some())
}

/// Le mieux nommé, par son nom ou celui de son dossier ; à égalité le plus récent, puis le premier par ordre de chemin.
fn nomme<'a>(fichiers: &[&'a Fichier], dossier: &str, reconnus: &[&[&str]]) -> Option<&'a Fichier> {
    let rang_de = |f: &Fichier| [sous_dossier(f, dossier), f.souche()].iter().filter_map(|n| rang(n, reconnus)).min();
    let classes = fichiers.iter().filter_map(|f| Some((rang_de(f)?, Reverse(f.modifie), f.chemin.as_str(), *f)));
    classes.min_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2))).map(|c| c.3)
}

fn unique<'a>(fichiers: &[&'a Fichier]) -> Option<&'a Fichier> {
    match fichiers {
        [seul] => Some(seul),
        _ => None,
    }
}

/// Un fichier que la boîte à outils a tiré d'un autre ne prend pas sa place tant que celui-ci est là.
pub(crate) fn sans_les_produits<'a>(fichiers: &[&'a Fichier]) -> Vec<&'a Fichier> {
    let la = |f: &Fichier, souche: &str| format!("{:?}\0{}\0{souche}", f.genre, f.parent());
    let presents: HashSet<String> = fichiers.iter().map(|f| la(f, &compose(f.souche()).to_lowercase())).collect();
    fichiers.iter().copied().filter(|f| !origine(f.souche()).is_some_and(|o| presents.contains(&la(f, &o)))).collect()
}

/// Dans un dossier de publication, « video sans musique » ou « video allégée » est une variante de « video » faite pour un
/// réseau, même plus récente. « video v2 », elle, la remplace.
fn sans_variante<'a>(finale: &'a Fichier, medias: &[&'a Fichier], dossier: &str) -> &'a Fichier {
    if rang(sous_dossier(finale, dossier), &FINALE[..1]).is_none() {
        return finale;
    }
    let est_la_base = |f: &&&Fichier| {
        let reste = finale.souche().strip_prefix(f.souche()).filter(|r| r.starts_with(|c: char| !c.is_alphanumeric()));
        f.parent() == finale.parent() && reste.is_some_and(|r| mots::mots(&mots::replier(r)).any(|m| !["v", "version"].contains(&m)))
    };
    medias.iter().filter(est_la_base).min_by_key(|f| f.souche().len()).copied().unwrap_or(finale)
}

/// Les rôles dans un dossier qui est une vidéo. Un son ne se regarde que s'il n'y a pas de vidéo, un rush que s'il n'y a rien d'autre.
pub(crate) fn roles<'a>(dossier: &str, fichiers: &[&'a Fichier]) -> BTreeMap<Role, &'a Fichier> {
    let fichiers = sans_les_produits(fichiers);
    let de = |genre| fichiers.iter().copied().filter(|f| f.genre == genre).collect::<Vec<_>>();
    let (videos, images, textes) = (de(Genre::Video), de(Genre::Image), de(Genre::Texte));
    let medias = if videos.is_empty() { de(Genre::Son) } else { videos };
    let finale = nomme(&medias, dossier, FINALE).map(|f| sans_variante(f, &medias, dossier));
    let recente = medias.iter().copied().min_by_key(|f| (est_un_dossier_de_rushs(sous_dossier(f, dossier)), Reverse(f.modifie), f.chemin.as_str()));
    let legende = nomme(&textes, dossier, LEGENDE);
    let sans_legende: Vec<_> = textes.iter().copied().filter(|t| nomme(&[*t], dossier, LEGENDE).is_none()).collect();
    let trouves = [
        (Role::Regarder, finale.or(recente)),
        (Role::Finale, finale),
        (Role::Couverture, nomme(&images, dossier, COUVERTURE).or_else(|| unique(&images))),
        (Role::Script, nomme(&sans_legende, dossier, SCRIPT).or_else(|| unique(&textes).filter(|_| legende.is_none()))),
        (Role::Legende, legende),
    ];
    trouves.into_iter().filter_map(|(role, fichier)| Some((role, fichier?))).collect()
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn film(chemin: &str, minute: u64) -> Fichier {
        Fichier { chemin: chemin.into(), genre: genre(std::path::Path::new(chemin)), octets: 1, modifie: SystemTime::UNIX_EPOCH + Duration::from_secs(60 * minute), nuage: false }
    }

    #[test]
    fn un_fichier_produit_ne_prend_pas_la_place_de_son_original() {
        let (original, allege) = (film("film final.mp4", 1), film("film final allégé 2.mp4", 2));
        let trouves = roles("", &[&original, &allege]);
        assert_eq!((trouves[&Role::Regarder].nom(), trouves[&Role::Finale].nom()), ("film final.mp4", "film final.mp4"));
        // Sans l'original, ou ailleurs, il redevient choisissable.
        assert_eq!(roles("", &[&allege])[&Role::Regarder].nom(), "film final allégé 2.mp4");
        let ailleurs = film("autre/film final allégé.mp4", 2);
        assert_eq!(roles("", &[&original, &ailleurs])[&Role::Regarder].nom(), "film final allégé.mp4");
    }

    #[test]
    fn le_dossier_d_une_piece_dit_aussi_ce_qu_elle_est() {
        let trouver = |chemins: &[(&str, u64)]| {
            let fichiers: Vec<_> = chemins.iter().map(|(c, minute)| film(&format!("lac/{c}"), *minute)).collect();
            roles("lac", &fichiers.iter().collect::<Vec<_>>())[&Role::Regarder].chemin.clone()
        };
        // La vidéo publiée passe devant les rendus plus récents, et devant ses propres variantes.
        assert_eq!(trouver(&[("publication/video.mp4", 1), ("publication/video-sans-musique.mp4", 3), ("rendus/essai.mp4", 4)]), "lac/publication/video.mp4");
        assert_eq!(trouver(&[("publication/video.mp4", 1), ("publication/video v2.mp4", 3)]), "lac/publication/video v2.mp4");
        assert_eq!(trouver(&[("exports/lac.mp4", 1), ("clip.mp4", 5)]), "lac/exports/lac.mp4");
        // Un rush ne se regarde que s'il n'y a rien d'autre.
        assert_eq!(trouver(&[("montage.mp4", 1), ("rushs/plan.mp4", 5)]), "lac/montage.mp4");
        assert_eq!(trouver(&[("rushs/un.mp4", 1), ("rushs/deux.mp4", 5)]), "lac/rushs/deux.mp4");
    }
}
