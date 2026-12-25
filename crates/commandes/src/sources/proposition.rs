//! Découper un relevé en vidéos, et choisir d'office la façon de le faire.
use super::releve::{Fichier, Releve};
use crate::reconnaitre::{compose, roles, sans_les_produits, titre};
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{Decoupe, Genre, Proposition, Role, VideoProposee};
use std::collections::BTreeMap;

/// Au-delà, un sous-dossier range des vidéos ; en dessous, c'est une vidéo et ses exports.
const PEU: usize = 12;

/// Une vidéo du relevé.
pub(crate) struct Unite<'a> {
    pub dossier: &'a str,
    pub titre: String,
    pub pieces: BTreeMap<Role, &'a Fichier>,
    /// Tout ce que contient son sous-dossier, ou le seul fichier qu'elle est.
    pub fichiers: Vec<&'a Fichier>,
}

/// Le sous-dossier de la source où est le fichier ; `None` s'il est posé à la racine.
fn sous_dossier(fichier: &Fichier) -> Option<&str> {
    fichier.chemin.split_once('/').map(|(tete, _)| tete)
}

fn par_sous_dossier(releve: &Releve) -> BTreeMap<&str, Vec<&Fichier>> {
    let mut groupes: BTreeMap<&str, Vec<&Fichier>> = BTreeMap::new();
    for fichier in &releve.fichiers {
        if let Some(dossier) = sous_dossier(fichier) {
            groupes.entry(dossier).or_default().push(fichier);
        }
    }
    groupes
}

/// Par dossier si plus de la moitié des vidéos sont dans des sous-dossiers qui en ont 12 au plus, sinon par fichier.
/// Les sons ne comptent que s'il n'y a aucune vidéo : ce sont d'ordinaire des musiques et des voix.
pub(crate) fn decoupe_d_office(releve: &Releve) -> Decoupe {
    let genre = if a_des_videos(releve) { Genre::Video } else { Genre::Son };
    let combien = |fichiers: &mut dyn Iterator<Item = &Fichier>| fichiers.filter(|f| f.genre == genre).count();
    let total = combien(&mut releve.fichiers.iter());
    let rangees: usize = par_sous_dossier(releve).into_values().map(|g| combien(&mut g.into_iter())).filter(|&n| n <= PEU).sum();
    if 2 * rangees > total { Decoupe::Dossier } else { Decoupe::Fichier }
}

pub(crate) fn a_des_videos(releve: &Releve) -> bool {
    releve.fichiers.iter().any(|f| f.genre == Genre::Video)
}

/// `sons` : par fichier, un son est aussi une vidéo (une source de podcasts).
pub(crate) fn unites(releve: &Releve, decoupe: Decoupe, sons: bool) -> Vec<Unite<'_>> {
    match decoupe {
        Decoupe::Dossier => par_sous_dossier(releve)
            .into_iter()
            .filter(|(_, fichiers)| fichiers.iter().any(|f| f.media()))
            .map(|(dossier, fichiers)| Unite { dossier, titre: titre(dossier), pieces: roles(&fichiers), fichiers })
            .collect(),
        Decoupe::Fichier => {
            let retenus: Vec<_> = releve.fichiers.iter().filter(|f| f.genre == Genre::Video || sons && f.genre == Genre::Son).collect();
            sans_les_produits(&retenus).into_iter().map(|f| Unite { dossier: f.parent(), titre: titre(f.souche()), pieces: BTreeMap::from([(Role::Regarder, f)]), fichiers: vec![f] }).collect()
        }
    }
}

/// Vidéos et sons que cette façon de lire laisse de côté.
fn laisses(releve: &Releve, decoupe: Decoupe, sons: bool) -> u32 {
    let laisse = |f: &&Fichier| match decoupe {
        Decoupe::Dossier => sous_dossier(f).is_none() && f.media(),
        Decoupe::Fichier => !sons && f.genre == Genre::Son,
    };
    releve.fichiers.iter().filter(laisse).count() as u32
}

pub(crate) fn proposer(nom: String, lieu: String, releve: &Releve, voulue: Option<Decoupe>) -> Proposition {
    let decoupe = voulue.unwrap_or_else(|| decoupe_d_office(releve));
    let sons = !a_des_videos(releve);
    let trouvees = unites(releve, decoupe, sons);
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
    Proposition { nom: compose(&nom).into_owned(), lieu, decoupe, videos: videos.collect(), laisses: laisses(releve, decoupe, sons), tronque }
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::time::SystemTime;

    fn trouvees(chemins: &[&str], sons: bool) -> Vec<String> {
        let fichiers = chemins.iter().map(|c| Fichier { chemin: (*c).into(), genre: crate::reconnaitre::genre(std::path::Path::new(c)), octets: 1, modifie: SystemTime::UNIX_EPOCH, nuage: false }).collect();
        unites(&Releve { fichiers, tronque: false }, Decoupe::Fichier, sons).iter().map(|u| u.fichiers[0].chemin.clone()).collect()
    }

    #[test]
    fn par_fichier_un_fichier_produit_n_est_pas_une_seconde_video() {
        assert_eq!(trouvees(&["film.mp4", "film allégé.mp4", "film allégé vertical 2.mp4"], false), ["film.mp4"]);
        assert_eq!(trouvees(&["voix.mp3", "voix volume réglé.mp3"], true), ["voix.mp3"]);
        // Sans son original, ou dans un autre dossier, il en est une.
        assert_eq!(trouvees(&["film allégé.mp4", "autre/film.mp4"], false), ["film allégé.mp4", "autre/film.mp4"]);
    }
}
