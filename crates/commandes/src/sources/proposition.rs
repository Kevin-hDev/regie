//! Découper un relevé en vidéos, et choisir d'office la façon de le faire.
use super::rangement::Rangement;
use super::releve::{lignee, Fichier, Releve};
use crate::reconnaitre::{compose, designe_une_piece, est_un_dossier_de_rushs, est_une_partie, roles, sans_les_produits, titre};
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{Decoupe, Genre, Proposition, Role, VideoProposee};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Une vidéo du relevé.
pub(crate) struct Unite<'a> {
    pub dossier: &'a str,
    pub titre: String,
    pub pieces: BTreeMap<Role, &'a Fichier>,
    /// Tout ce que contient son dossier, ou le fichier qu'elle est suivi de ce qui porte son nom.
    pub fichiers: Vec<&'a Fichier>,
}

/// Par dossier si plus de la moitié des vidéos sont dans des dossiers qui en sont une, sinon par fichier.
/// Les sons ne comptent que s'il n'y a aucune vidéo : ce sont d'ordinaire des musiques et des voix.
pub(crate) fn decoupe_d_office(releve: &Releve) -> Decoupe {
    let genre = if a_des_videos(releve) { Genre::Video } else { Genre::Son };
    let total = releve.fichiers.iter().filter(|f| f.genre == genre).count();
    let rangement = Rangement::new(releve, genre);
    let rangees: usize = par_dossier(releve, genre, &HashSet::new()).0.iter().filter(|u| !rangement.est_du_vrac(u.dossier)).map(|u| u.fichiers.iter().filter(|f| f.genre == genre).count()).sum();
    if 2 * rangees > total { Decoupe::Dossier } else { Decoupe::Fichier }
}

pub(crate) fn a_des_videos(releve: &Releve) -> bool {
    releve.fichiers.iter().any(|f| f.genre == Genre::Video)
}

/// Les vidéos d'une source, et combien de vidéos et de sons cette façon de lire laisse de côté.
/// `sons` : un son est aussi une vidéo (une source de podcasts). `connus` : les dossiers dont la découpe ne change plus.
pub(crate) fn unites<'a>(releve: &'a Releve, decoupe: Decoupe, sons: bool, connus: &HashSet<Cow<'_, str>>) -> (Vec<Unite<'a>>, u32) {
    match decoupe {
        Decoupe::Dossier => par_dossier(releve, if sons { Genre::Son } else { Genre::Video }, connus),
        Decoupe::Fichier => par_fichier(releve, sons),
    }
}

fn par_dossier<'a>(releve: &'a Releve, genre: Genre, connus: &HashSet<Cow<'_, str>>) -> (Vec<Unite<'a>>, u32) {
    let mut groupes: BTreeMap<&str, Vec<&Fichier>> = Rangement::new(releve, genre).videos(connus).into_iter().map(|d| (d, Vec::new())).collect();
    let mut laisses = 0;
    for fichier in &releve.fichiers {
        match lignee(fichier.parent()).find(|d| groupes.contains_key(d)).and_then(|d| groupes.get_mut(d)) {
            Some(groupe) => groupe.push(fichier),
            None => laisses += u32::from(fichier.media()),
        }
    }
    let unite = |(dossier, fichiers): (&'a str, Vec<&'a Fichier>)| Unite { dossier, titre: titre(dossier.rsplit('/').next().unwrap_or(dossier)), pieces: roles(dossier, &fichiers), fichiers };
    (groupes.into_iter().map(unite).collect(), laisses)
}

/// Où se retrouvent une vidéo et ce qui l'accompagne : « Exports/lac.mp4 » et « Miniatures/lac.jpg » sont du même endroit.
fn foyer(fichier: &Fichier) -> &str {
    lignee(fichier.parent()).find(|d| !est_une_partie(d.rsplit('/').next().unwrap_or(d))).unwrap_or("")
}

/// Les noms de vidéo auxquels un fichier peut répondre : « lac.jpg » à « lac », « lac couverture.jpg » aussi.
fn noms_de_video(fichier: &Fichier) -> impl Iterator<Item = &str> {
    let souche = fichier.souche();
    let coupes = souche.char_indices().rev().filter(|(_, c)| !c.is_alphanumeric()).map(|(ou, _)| &souche[..ou]);
    std::iter::once(souche).chain(coupes.take(if designe_une_piece(fichier) { usize::MAX } else { 0 }))
}

fn par_fichier(releve: &Releve, sons: bool) -> (Vec<Unite<'_>>, u32) {
    let retenus: Vec<_> = releve.fichiers.iter().filter(|f| f.genre == Genre::Video || sons && f.genre == Genre::Son).collect();
    let musiques = releve.fichiers.iter().filter(|f| !sons && f.genre == Genre::Son).count();
    // Des rushs à côté de vidéos finies ne sont pas des vidéos de plus.
    let (rushs, finies): (Vec<_>, Vec<_>) = sans_les_produits(&retenus).into_iter().partition(|f| lignee(f.parent()).any(|d| est_un_dossier_de_rushs(d.rsplit('/').next().unwrap_or(d))));
    let (videos, rushs) = if finies.is_empty() { (rushs, 0) } else { (finies, rushs.len()) };
    let cle = |f: &Fichier, nom: &str| (foyer(f).to_owned(), compose(nom).to_lowercase());
    let mut autour: HashMap<_, Vec<&Fichier>> = videos.iter().map(|f| (cle(f, f.souche()), Vec::new())).collect();
    for fichier in releve.fichiers.iter().filter(|f| !f.media()) {
        if let Some(siens) = noms_de_video(fichier).map(|n| cle(fichier, n)).find(|c| autour.contains_key(c)).and_then(|c| autour.get_mut(&c)) {
            siens.push(fichier);
        }
    }
    let unites = videos.iter().copied().map(|f| {
        let siens = autour.get(&cle(f, f.souche())).into_iter().flatten().copied();
        let fichiers: Vec<&Fichier> = std::iter::once(f).chain(siens).collect();
        let mut pieces = roles(foyer(f), &fichiers);
        pieces.remove(&Role::Finale);
        Unite { dossier: f.parent(), titre: titre(f.souche()), pieces, fichiers }
    });
    (unites.collect(), (musiques + rushs) as u32)
}

pub(crate) fn proposer(nom: String, lieu: String, releve: &Releve, voulue: Option<Decoupe>) -> Proposition {
    let decoupe = voulue.unwrap_or_else(|| decoupe_d_office(releve));
    let sons = !a_des_videos(releve);
    let sons_seuls = if sons { releve.fichiers.iter().filter(|f| f.genre == Genre::Son).count() as u32 } else { 0 };
    let (trouvees, laisses) = unites(releve, decoupe, sons, &HashSet::new());
    let tronque = releve.tronque || trouvees.len() > VIDEOS_MAX;
    let videos = trouvees.into_iter().take(VIDEOS_MAX).map(|u| {
        // Le dossier est déjà le titre de la vidéo : ses fichiers ne le redisent pas.
        let redit = if decoupe == Decoupe::Dossier { format!("{}/", u.dossier) } else { String::new() };
        let court = |f: &Fichier| f.chemin.strip_prefix(&redit).unwrap_or(&f.chemin).to_owned();
        VideoProposee {
            titre: u.titre,
            dossier: u.dossier.to_owned(),
            pieces: u.pieces.into_iter().map(|(role, f)| (role, court(f))).collect(),
            fichiers: u.fichiers.len() as u32,
        }
    });
    Proposition { nom: compose(&nom).into_owned(), lieu, decoupe, videos: videos.collect(), laisses, sons_seuls, tronque }
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::time::SystemTime;

    fn trouvees(chemins: &[&str], sons: bool) -> Vec<String> {
        let fichiers = chemins.iter().map(|c| Fichier { chemin: (*c).into(), genre: crate::reconnaitre::genre(std::path::Path::new(c)), octets: 1, modifie: SystemTime::UNIX_EPOCH, nuage: false }).collect();
        unites(&Releve { fichiers, tronque: false }, Decoupe::Fichier, sons, &HashSet::new()).0.iter().map(|u| u.fichiers[0].chemin.clone()).collect()
    }

    #[test]
    fn par_fichier_un_fichier_produit_n_est_pas_une_seconde_video() {
        assert_eq!(trouvees(&["film.mp4", "film allégé.mp4", "film allégé vertical 2.mp4"], false), ["film.mp4"]);
        assert_eq!(trouvees(&["voix.mp3", "voix volume réglé.mp3"], true), ["voix.mp3"]);
        // Sans son original, ou dans un autre dossier, il en est une.
        assert_eq!(trouvees(&["film allégé.mp4", "autre/film.mp4"], false), ["film allégé.mp4", "autre/film.mp4"]);
    }
}
