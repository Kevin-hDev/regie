//! Où la vidéo sort, et si son fichier convient à chaque réseau : sa taille, ses codecs, sa durée.
use super::faits::Faits;
use super::{centieme, memes_proportions, Trouve, A_PEINE};
use crate::medias::a_une_image;
use regie_formats::{Compte, Constat, ControleNote, EtatFichier, Limites, Reseau};

/// À 0,05 s près : l'écart entre deux façons de compter la même durée.
const DUREE_PRES_S: f64 = 0.05;

pub(super) struct Cible<'a> {
    pub compte: Option<&'a Compte>,
    pub reseaux: Vec<(Reseau, &'a Limites)>,
}

/// Le compte de la fiche ; à défaut, le seul de l'atelier. Il a pu être retiré depuis.
pub(super) fn viser<'a>(comptes: &'a [Compte], note: &ControleNote) -> Cible<'a> {
    let seul = if let [seul] = comptes { Some(seul) } else { None };
    let compte = comptes.iter().find(|c| note.compte.as_ref() == Some(&c.id)).or(seul);
    let reseaux = compte.into_iter().flat_map(|c| &c.reseaux).filter(|(reseau, _)| !note.sans.contains(reseau)).map(|(reseau, limites)| (*reseau, limites)).collect();
    Cible { compte, reseaux }
}

pub(super) fn compte(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<Trouve> {
    let manque = match cible.compte {
        None if faits.regles.comptes.is_empty() => Constat::SansCompte,
        None => Constat::CompteAChoisir,
        Some(_) if cible.reseaux.is_empty() => Constat::SansReseau,
        Some(_) => return Vec::new(),
    };
    vec![(None, manque)]
}

pub(super) fn fichier(faits: &Faits<'_>) -> Vec<Trouve> {
    let etat = faits.vu.fichier;
    if etat == EtatFichier::Present { Vec::new() } else { vec![(None, Constat::FichierAbsent { etat })] }
}

pub(super) fn format(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<Trouve> {
    let Some(mesures) = &faits.vu.mesures else { return vec![(None, Constat::PasMesure)] };
    let mut trouves = Vec::new();
    for &(reseau, limites) in &cible.reseaux {
        let mut dire = |constat| trouves.push((Some(reseau), constat));
        match (mesures.largeur, mesures.hauteur, limites.taille) {
            (Some(largeur), Some(hauteur), Some(voulue)) => {
                let assez_grande = largeur >= voulue.largeur && hauteur >= voulue.hauteur;
                if !assez_grande || !memes_proportions((largeur, hauteur), voulue) {
                    dire(Constat::AutreTaille { reseau, largeur, hauteur, voulue });
                }
            }
            (_, _, Some(_)) if a_une_image(mesures) => dire(Constat::PasMesure),
            _ => {}
        }
        let connu = reseau.connu();
        let refuse = |codec: &Option<String>, liste: &[String]| codec.clone().filter(|c| !liste.is_empty() && !liste.contains(c));
        if let Some(codec) = refuse(&mesures.codec_video, &connu.codecs_image) {
            dire(Constat::CodecImage { reseau, codec });
        }
        if let Some(codec) = refuse(&mesures.codec_son, &connu.codecs_son) {
            dire(Constat::CodecSon { reseau, codec });
        }
    }
    trouves
}

pub(super) fn duree(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<Trouve> {
    let Some(mesures) = &faits.vu.mesures else { return vec![(None, Constat::PasMesure)] };
    let duree_s = centieme(mesures.duree_s);
    let par_reseau = cible.reseaux.iter().flat_map(|&(reseau, limites)| {
        let courte = limites.duree_min_s.filter(|min_s| duree_s < min_s - DUREE_PRES_S - A_PEINE).map(|min_s| Constat::TropCourte { reseau, duree_s, min_s });
        let longue = limites.duree_max_s.filter(|max_s| duree_s > max_s + DUREE_PRES_S + A_PEINE).map(|max_s| Constat::TropLongue { reseau, duree_s, max_s });
        [courte, longue].into_iter().flatten().map(move |constat| (Some(reseau), constat))
    });
    par_reseau.collect()
}
