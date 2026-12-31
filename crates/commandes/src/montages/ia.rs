//! Ce qu'une IA lit d'un montage en plus de son fichier : ce qui est prêt de ses médias, la voix, la crête de chaque son.
use super::garder::{ouvrir, Lecture};
use super::prets::{chercher, SonPret};
use super::vue::{la_voix, Ouvert, NIVEAUX_MAX};
use crate::chemins::lire_borne;
use crate::medias::wav::{FREQUENCE, MUET, PAS};
use crate::pose::mixage::fin_de;
use crate::Regie;
use regie_formats::{Erreur, EtatFichier, Id, Montage, Partie};
use std::collections::BTreeMap;

pub(crate) enum PourIa {
    Aucun,
    TropRecent,
    Illisible,
    Lu(Box<Lu>),
}

pub(crate) struct Lu {
    pub montage: Montage,
    /// Ce qui empêche de se servir d'un média.
    pub pannes: BTreeMap<Id, String>,
    pub voix: Vec<(f64, f64)>,
    /// En dB, pour chaque son dont les niveaux sont prêts.
    pub cretes: BTreeMap<Id, f64>,
}

pub(crate) fn pour_l_ia(regie: &Regie, video: &Id) -> Result<PourIa, Erreur> {
    let mut ouvert = {
        let etat = &mut *regie.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        atelier.video(video)?;
        match ouvrir(&atelier.racine, video)? {
            Lecture::Aucun => return Ok(PourIa::Aucun),
            Lecture::TropRecent => return Ok(PourIa::TropRecent),
            Lecture::Illisible => return Ok(PourIa::Illisible),
            Lecture::Lu(montage) => Ouvert::new(atelier, *montage, sources),
        }
    };
    let situations = ouvert.situations();
    let montage = ouvert.montage;
    let (mut pannes, mut prets) = (BTreeMap::new(), Vec::new());
    for (media, situation) in montage.medias.iter().zip(situations) {
        let panne = match situation {
            Err(EtatFichier::DansLeNuage) => Some("resté en ligne, pas sur cet ordinateur".to_owned()),
            Err(_) => Some("introuvable".to_owned()),
            Ok(situe) => {
                let pret = chercher(&regie.medias.copies, &montage, media, &situe);
                prets.extend(pret.sons.into_iter().map(|son| (media.id.clone(), son)));
                pret.panne
            }
        };
        pannes.extend(panne.map(|panne| (media.id.clone(), panne)));
    }
    let voix = la_voix(&montage, &prets);
    let cretes = montage.sons().filter_map(|son| Some((son.id.clone(), crete(&montage, son, &prets)?))).collect();
    Ok(PourIa::Lu(Box::new(Lu { montage, pannes, voix, cretes })))
}

/// Le plus fort de ce que ce son fait entendre, avant son volume. Un silence est à -127,5 dB.
fn crete(montage: &Montage, son: &Partie, prets: &[(Id, SonPret)]) -> Option<f64> {
    let pret = prets.iter().find(|(media, pret)| *media == son.morceau && pret.sert(son))?;
    let niveaux = lire_borne(&pret.1.niveaux, NIVEAUX_MAX).ok()?;
    let longueur = fin_de(son.debut_s, son.duree_s, montage.reste_s(son), montage.duree_s()) - son.debut_s;
    let pas_par_s = (FREQUENCE / PAS) as f64;
    let de = ((son.depart_s / son.vitesse * pas_par_s).round() as usize).min(niveaux.len());
    let a = (de + (longueur * pas_par_s).round() as usize).min(niveaux.len());
    let plus_fort = niveaux[de..a].iter().copied().min().unwrap_or(MUET);
    Some(0.0 - f64::from(plus_fort) / 2.0)
}
