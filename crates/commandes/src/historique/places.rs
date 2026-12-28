//! Ce qui se garde de l'historique. L'utilisateur et une IA ont chacun leurs places : en bouclant, elle effacerait sinon tout ce que
//! l'utilisateur peut annuler.
use super::dossiers::{ids_de, tete, Lieu, RACINE};
use super::Entree;
use crate::fiches::sous_dossiers;
use crate::horloge::age_ms;
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTIONS_PAR_DOSSIER, HISTORIQUES_VIDEOS, HISTORIQUES_VIDEOS_RETRAITS};
use regie_formats::{Auteur, Erreur, Id};
use std::collections::HashSet;
use std::path::Path;

/// À qui est une place. Ce qu'une IA retire a les siennes : ses autres actions rendraient sinon ses retraits définitifs.
#[derive(Clone, Copy, PartialEq)]
enum Main {
    Utilisateur,
    Ia,
    Retrait,
}

/// Autant de sortes de places que `Main` en nomme.
pub(super) const MAINS: usize = 3;

/// Ce qui ne se lit pas compte pour un geste de l'utilisateur.
fn main_de(tete: Option<&Entree>) -> Main {
    match tete {
        Some(Entree { par: Auteur::Ia, retire, .. }) => if *retire { Main::Retrait } else { Main::Ia },
        _ => Main::Utilisateur,
    }
}

/// De la plus récente à la plus ancienne, puis celles qu'aucune date ne range et celles du futur : elles partent les premières.
/// `ids` est trié.
pub(super) fn de_la_derniere(ids: Vec<Id>) -> Vec<Id> {
    let (datees, autres): (Vec<Id>, Vec<Id>) = ids.into_iter().rev().partition(|id| age_ms(id).is_some());
    [datees, autres].concat()
}

/// Vrai tant qu'il reste une place. Un lot n'en prend qu'une : à moitié oublié, il ne s'annulerait plus qu'à moitié.
fn places(chacun: [usize; MAINS]) -> impl FnMut(Main, Option<Id>) -> bool {
    let (mut prises, mut lots) = ([0; MAINS], HashSet::new());
    move |main, lot| {
        if lot.as_ref().is_some_and(|lot| lots.contains(lot)) {
            return true;
        }
        let prises = &mut prises[main as usize];
        *prises += 1;
        let libre = *prises <= chacun[main as usize];
        lots.extend(lot.filter(|_| libre));
        libre
    }
}

/// Les actions qui se gardent, parmi celles d'un dossier ou de tous, dans l'ordre où elles viennent. `chacun` : ce qu'un auteur peut
/// en avoir en tout, celles d'un lot comptées une à une.
pub(super) fn gardees(atelier: &Path, lieux: Vec<Lieu>, chacun: usize) -> Vec<Lieu> {
    let mut place = places([ACTIONS_ANNULABLES, ACTIONS_ANNULABLES, ACTIONS_PAR_DOSSIER]);
    let mut rangs = [0; MAINS];
    let mut ordre: Vec<(bool, usize)> = lieux.iter().enumerate().map(|(rang, lieu)| (age_ms(&lieu.id).is_none(), rang)).collect();
    ordre.sort_unstable();
    let mut gardees = vec![false; lieux.len()];
    for (_, rang) in ordre {
        let tete = tete(atelier, &lieux[rang]);
        let main = main_de(tete.as_ref());
        rangs[main as usize] += 1;
        gardees[rang] = rangs[main as usize] <= chacun && place(main, tete.and_then(|e| e.lot).map(|lot| lot.id));
    }
    lieux.into_iter().zip(gardees).filter_map(|(lieu, gardee)| gardee.then_some(lieu)).collect()
}

/// L'historique d'une vidéo, en bref.
struct Resume {
    video: Id,
    main: Main,
    lots: HashSet<Id>,
    /// Sa dernière action ; celle de l'utilisateur s'il y en a une, sinon une IA qui repasse sur d'anciennes vidéos changerait lesquelles
    /// des siennes sont les dernières. `None` : aucune n'a de date sûre.
    derniere: Option<Id>,
}

fn resume(atelier: &Path, video: Id) -> Result<Resume, Erreur> {
    let ids = de_la_derniere(ids_de(atelier, Some(&video))?);
    let tetes: Vec<_> = ids.into_iter().map(|id| Lieu { video: Some(video.clone()), id }).map(|lieu| (tete(atelier, &lieu), lieu.id)).collect();
    let de = |main: Main| tetes.iter().any(|(tete, _)| main_de(tete.as_ref()) == main);
    let main = [Main::Utilisateur, Main::Retrait].into_iter().find(|main| de(*main)).unwrap_or(Main::Ia);
    let compte = |tete: &Option<Entree>| main != Main::Utilisateur || main_de(tete.as_ref()) == main;
    let derniere = tetes.iter().find(|(tete, id)| compte(tete) && age_ms(id).is_some()).map(|(_, id)| id.clone());
    Ok(Resume { video, main, lots: tetes.into_iter().filter_map(|(tete, _)| Some(tete?.lot?.id)).collect(), derniere })
}

/// Les vidéos dont l'historique se garde, puis les autres. Un lot gardé dans l'une l'est dans toutes, même retouchées depuis.
pub(super) fn partager(atelier: &Path) -> Result<(Vec<Id>, Vec<Id>), Erreur> {
    let mut place = places([HISTORIQUES_VIDEOS, HISTORIQUES_VIDEOS, HISTORIQUES_VIDEOS_RETRAITS]);
    let mut reste = sous_dossiers(atelier, RACINE)?.into_iter().map(|video| resume(atelier, video)).collect::<Result<Vec<_>, _>>()?;
    reste.sort_by(|a, b| b.derniere.cmp(&a.derniere));
    let (mut gardees, mut lots) = (Vec::new(), HashSet::new());
    // Une vidéo gardée pour un lot en amène d'autres : on repasse tant qu'il en vient. Les places, elles, se donnent au premier passage.
    loop {
        let avant = reste.len();
        reste.retain(|resume| {
            let garde = !resume.lots.is_disjoint(&lots) || place(resume.main, None);
            if garde {
                lots.extend(resume.lots.iter().cloned());
                gardees.push(resume.video.clone());
            }
            !garde
        });
        if reste.len() == avant {
            return Ok((gardees, reste.into_iter().map(|resume| resume.video).collect()));
        }
    }
}
