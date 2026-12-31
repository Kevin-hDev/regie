//! Les fichiers que des montages désignent dans une source, et ce qu'ils deviennent quand on les range ailleurs. Comme pour
//! une fiche, rien n'est deviné : un nouveau chemin seulement s'il est sûr.
use super::garder::trace;
use super::{est_sortie, modifiables, MontageResume};
use crate::historique::{noter_reperes, Changement};
use crate::atelier::Atelier;
use crate::chemins::resoudre_dans;
use crate::etat::Sources;
use crate::reconnaitre::compose;
use crate::sources::{par_repere, Perdu, Place, Reperes, Terrain};
use regie_formats::{Erreur, Fabrique, Fiche, Id, OrigineMedia, Repere};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

#[derive(Clone, PartialEq)]
pub(crate) struct Monte {
    pub video: Id,
    pub media: Id,
    /// Relatif à la source.
    pub chemin: String,
    pub repere: Repere,
}

pub(crate) fn dans(montages: &BTreeMap<Id, MontageResume>, source: &Id) -> Vec<Monte> {
    let mut montes = Vec::new();
    for (video, resume) in montages {
        let MontageResume::Lu { medias, .. } = resume else { continue };
        for media in medias {
            if let OrigineMedia::Fichier { source: sienne, chemin, repere } = &media.origine {
                if sienne == source {
                    montes.push(Monte { video: video.clone(), media: media.id.clone(), chemin: chemin.clone(), repere: repere.clone() });
                }
            }
        }
    }
    montes
}

/// La version qu'une neuve peut remplacer. `None` si un montage s'en sert : la remplacer changerait une autre vidéo. Un montage
/// qui ne se lit pas compte comme s'il s'en servait, sauf celui d'une vidéo retirée.
pub(crate) fn a_remplacer(atelier: &Atelier, sources: &Sources, racine: &Path, ancienne: Fabrique) -> Option<Fabrique> {
    let Ok(place) = resoudre_dans(racine, &ancienne.chemin) else { return Some(ancienne) };
    let lue = |source: &Id| {
        let racine = sources.racine(source).ok();
        dans(&atelier.montages, source).iter().any(|monte| racine.as_ref().and_then(|r| resoudre_dans(r, &monte.chemin).ok()).as_ref() == Some(&place))
    };
    let illisible = atelier.montages.iter().any(|(video, resume)| matches!(resume, MontageResume::Illisible) && atelier.fiches.par_id.contains_key(video));
    (!illisible && !atelier.fiche.sources.iter().any(|source| lue(&source.id))).then_some(ancienne)
}

/// Change le chemin de ceux qu'on retrouve, et les rend. `renommes` : la vidéo, son dossier d'avant et le nouveau ; le
/// dossier `médias` n'est jamais relevé, le repère ne retrouverait pas ses copies.
pub(crate) fn retrouver(montes: &mut [Monte], renommes: &[(Id, String, String)], terrain: &Terrain<'_>, reperes: &mut Reperes, ignore: impl Fn(&str) -> bool) -> Vec<Monte> {
    let absent = |chemin: &str| matches!(terrain.place(chemin), Place::Absente);
    let mut neufs: HashMap<usize, String> = HashMap::new();
    let mut perdus = Vec::new();
    let mut vus = HashMap::new();
    for (rang, monte) in montes.iter().enumerate().filter(|(_, m)| absent(&m.chemin)) {
        let renomme = renommes.iter().filter(|(video, _, _)| *video == monte.video).find_map(|(_, avant, neuf)| {
            // Le Mac peut rendre un même nom accentué sous deux formes.
            Some(format!("{neuf}{}", compose(&monte.chemin).strip_prefix(compose(avant).as_ref()).filter(|r| r.starts_with('/'))?))
        });
        match renomme.filter(|chemin| !absent(chemin)) {
            Some(chemin) => drop(neufs.insert(rang, chemin)),
            // Un seul réclamant par fichier cherché : deux montages peuvent désigner le même.
            None => {
                vus.entry((monte.chemin.as_str(), &monte.repere)).or_insert_with(|| {
                    perdus.push(Perdu { fiche: rang, chemin: &monte.chemin, repere: &monte.repere });
                    rang
                });
            }
        }
    }
    let trouves = par_repere(&perdus, terrain, reperes, &HashSet::new(), ignore);
    for (rang, monte) in montes.iter().enumerate() {
        let cherche = vus.get(&(monte.chemin.as_str(), &monte.repere)).and_then(|&premier| trouves.get(&(premier, monte.chemin.as_str())));
        if let Some(fichier) = cherche.filter(|_| !neufs.contains_key(&rang)) {
            neufs.insert(rang, fichier.chemin.clone());
        }
    }
    let mut changes = Vec::new();
    for (rang, chemin) in neufs {
        montes[rang].chemin = chemin;
        changes.push(montes[rang].clone());
    }
    changes
}

/// Écrit ce qu'on a retrouvé. Ce n'est pas un geste de l'utilisateur : rien à annuler. Rend les vidéos changées.
pub(crate) fn noter(atelier: &mut Atelier, changes: Vec<Monte>) -> Result<Vec<Id>, Erreur> {
    let mut par_video: BTreeMap<Id, Vec<Monte>> = BTreeMap::new();
    changes.into_iter().for_each(|m| par_video.entry(m.video.clone()).or_default().push(m));
    let (mut videos, mut changements) = (Vec::new(), Vec::new());
    for (video, montes) in par_video {
        // Devenu illisible, ou écrit par une Régie plus récente : on n'y touche pas, la relecture suivante réessaiera.
        let Ok(Some(mut montage)) = modifiables(&atelier.racine, &video) else { continue };
        for media in &mut montage.medias {
            let neuf = montes.iter().find(|m| m.media == media.id).map(|m| m.chemin.clone());
            if let (OrigineMedia::Fichier { chemin, .. }, Some(neuf)) = (&mut media.origine, neuf) {
                *chemin = neuf;
            }
        }
        // Retirée de « Montages », elle le reste : personne n'a touché à son montage.
        let retiree = atelier.video(&video).ok().filter(|f| est_sortie(f, atelier.montages.get(&video).map(MontageResume::trace)));
        if let Some(fiche) = retiree {
            let fiche = Fiche { hors_montages: Some(trace(&montage)?), ..fiche.clone() };
            changements.push(Changement::Fiche(video.clone(), Some(Box::new(fiche))));
        }
        videos.push(video.clone());
        changements.push(Changement::Montage(video, Some(Box::new(montage))));
    }
    if !changements.is_empty() {
        noter_reperes(atelier, changements)?;
    }
    Ok(videos)
}
