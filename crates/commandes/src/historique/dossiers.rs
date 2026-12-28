//! Où se range chaque action : `historique/<vidéo>/` quand tout ce qu'elle défait est à une seule vidéo, `historique/` sinon.
use super::{Defaire, Entree};
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer, effacer_dossier};
use crate::erreurs::disque;
use crate::fiches::{ids, sous_dossiers};
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTIONS_PAR_DOSSIER, HISTORIQUES_VIDEOS};
use regie_formats::{Auteur, Erreur, Id};
use std::collections::HashSet;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::Path;

pub(super) const RACINE: &str = "historique";
/// Une action de Régie dit en moins que cela tout ce qui précède `defaire`.
const TETE_OCTETS: u64 = 8 * 1024;

#[derive(Clone, PartialEq)]
pub(super) struct Lieu {
    pub video: Option<Id>,
    pub id: Id,
}

fn dossier(video: Option<&Id>) -> String {
    video.map_or(RACINE.into(), |video| format!("{RACINE}/{video}"))
}

impl Lieu {
    /// Le contenu décide, pas le champ `video` de l'action : c'est lui qui dit ce qu'une annulation changera.
    pub(super) fn de(entree: &Entree) -> Self {
        let mut videos = entree.defaire.iter().map(Defaire::video);
        let premiere = videos.next().flatten().filter(|premiere| videos.all(|v| v == Some(*premiere)));
        Self { video: premiere.cloned(), id: entree.id.clone() }
    }

    pub(super) fn chemin(&self) -> String {
        format!("{}/{}.json", dossier(self.video.as_ref()), self.id)
    }
}

/// Le nom que Régie donne à l'action `id`, quel que soit son dossier.
pub(crate) fn est_une_action(relatif: &str, id: &Id) -> bool {
    let video = match relatif.split('/').collect::<Vec<_>>()[..] {
        [_, _] => None,
        [_, video, _] => Id::try_from(video.to_owned()).ok(),
        _ => return false,
    };
    relatif == Lieu { video, id: id.clone() }.chemin()
}

/// Les vidéos qui ont un historique, de la dernière touchée à la plus ancienne.
fn videos(atelier: &Path) -> Result<Vec<Id>, Erreur> {
    let mut datees = Vec::new();
    for video in sous_dossiers(atelier, RACINE)? {
        datees.push((ids(atelier, &dossier(Some(&video)), ".json")?.pop(), video));
    }
    datees.sort_by(|a, b| b.cmp(a));
    Ok(datees.into_iter().map(|(_, video)| video).collect())
}

/// Ce qui ne se lit pas compte pour un geste de l'utilisateur.
pub(super) fn de_l_ia(atelier: &Path, lieu: &Lieu) -> bool {
    tete(atelier, lieu).is_some_and(|e| e.par == Auteur::Ia)
}

/// Aucun geste de l'utilisateur dans ce dossier, et les lots dont il a une action.
fn resume(atelier: &Path, video: &Id) -> (bool, HashSet<Id>) {
    let Ok(ids) = ids(atelier, &dossier(Some(video)), ".json") else { return Default::default() };
    let tetes: Vec<_> = ids.into_iter().map(|id| tete(atelier, &Lieu { video: Some(video.clone()), id })).collect();
    (tetes.iter().all(|t| t.as_ref().is_some_and(|e| e.par == Auteur::Ia)), tetes.into_iter().filter_map(|t| Some(t?.lot?.id)).collect())
}

fn lot(atelier: &Path, lieu: &Lieu) -> Option<Id> {
    tete(atelier, lieu)?.lot.map(|lot| lot.id)
}

/// Vrai tant qu'il reste une place à l'auteur. L'utilisateur et l'IA ont chacun les leurs : en bouclant, elle effacerait sinon
/// tout ce que l'utilisateur peut annuler. Un lot n'en prend qu'une : à moitié oublié, il ne s'annulerait plus qu'à moitié.
fn places(chacun: usize) -> impl FnMut(bool, Option<Id>) -> bool {
    let (mut prises, mut lots) = ([0, 0], HashSet::new());
    move |de_l_ia, lot| {
        if lot.as_ref().is_some_and(|lot| lots.contains(lot)) {
            return true;
        }
        let prises = &mut prises[usize::from(de_l_ia)];
        *prises += 1;
        let libre = *prises <= chacun;
        lots.extend(lot.filter(|_| libre));
        libre
    }
}

/// Les actions qui se gardent, parmi celles d'un dossier ou de tous, la plus récente d'abord.
pub(super) fn gardees(atelier: &Path) -> impl FnMut(&Lieu) -> bool + '_ {
    let mut place = places(ACTIONS_ANNULABLES);
    move |lieu| place(de_l_ia(atelier, lieu), lot(atelier, lieu))
}

/// Les vidéos dont l'historique se garde, puis les autres. Un lot gardé dans l'une l'est dans toutes, même retouchées depuis.
fn partager(atelier: &Path) -> Result<(Vec<Id>, Vec<Id>), Erreur> {
    let mut place = places(HISTORIQUES_VIDEOS);
    let mut reste: Vec<_> = videos(atelier)?.into_iter().map(|video| (resume(atelier, &video), video)).collect();
    let (mut gardees, mut lots) = (Vec::new(), HashSet::new());
    // Une vidéo gardée pour un lot en amène d'autres : on repasse tant qu'il en vient. Les places, elles, se donnent au premier passage.
    loop {
        let avant = reste.len();
        reste.retain(|((de_l_ia, siens), video)| {
            let garde = !siens.is_disjoint(&lots) || place(*de_l_ia, None);
            if garde {
                lots.extend(siens.iter().cloned());
                gardees.push(video.clone());
            }
            !garde
        });
        if reste.len() == avant {
            return Ok((gardees, reste.into_iter().map(|(_, video)| video).collect()));
        }
    }
}

/// Les actions d'une vidéo, ou toutes ; la plus récente d'abord. Aucune n'est lue en entier.
pub(super) fn lieux(atelier: &Path, video: Option<&Id>) -> Result<Vec<Lieu>, Erreur> {
    let dossiers = match video {
        Some(video) => vec![Some(video.clone())],
        None => std::iter::once(None).chain(partager(atelier)?.0.into_iter().map(Some)).collect(),
    };
    let mut lieux = Vec::new();
    for video in dossiers {
        let ids = ids(atelier, &dossier(video.as_ref()), ".json")?;
        lieux.extend(ids.into_iter().rev().take(ACTIONS_PAR_DOSSIER).map(|id| Lieu { video: video.clone(), id }));
    }
    lieux.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(lieux)
}

/// L'action sans ce qu'elle défait. `None` : illisible, ou écrite autrement que par Régie ; on ne sait pas si elle est annulée.
pub(super) fn tete(atelier: &Path, lieu: &Lieu) -> Option<Entree> {
    const DEFAIRE: &[u8] = b"\"defaire\":";
    let mut debut = Vec::new();
    File::open(morceau(atelier, &lieu.chemin(), Sorte::Fichier).ok()?).ok()?.take(TETE_OCTETS).read_to_end(&mut debut).ok()?;
    // Dans un texte, les guillemets seraient précédés d'une barre : le premier trouvé est le bon.
    let fin = debut.windows(DEFAIRE.len()).position(|m| m == DEFAIRE)? + DEFAIRE.len();
    debut.truncate(fin);
    debut.extend_from_slice(b"[]}");
    serde_json::from_slice(&debut).ok()
}

/// Quand cette action a été annulée, si elle l'est.
pub(super) fn annulee(atelier: &Path, lieu: &Lieu) -> Option<Id> {
    tete(atelier, lieu)?.annulee
}

/// Celles qu'une nouvelle action au même endroit fait oublier. Pas un geste de l'utilisateur annulé par une IA : il ne l'a peut-être
/// pas encore vu, et doit pouvoir le rétablir.
pub(super) fn annulees(atelier: &Path, video: Option<&Id>) -> Result<Vec<Lieu>, Erreur> {
    let toutes = ids(atelier, &dossier(video), ".json")?;
    Ok(toutes.into_iter().map(|id| Lieu { video: video.cloned(), id }).filter(|lieu| tete(atelier, lieu).is_some_and(|e| oubliable(&e))).collect())
}

fn oubliable(entree: &Entree) -> bool {
    entree.annulee.is_some() && !(entree.par == Auteur::Utilisateur && entree.annulee_par == Some(Auteur::Ia))
}

/// Ne laisse que les dernières actions d'un dossier, et retire celui d'une vidéo s'il est vide.
fn raccourcir(atelier: &Path, video: Option<&Id>) -> Result<(), Erreur> {
    let ids = ids(atelier, &dossier(video), ".json")?;
    if ids.is_empty() {
        return vider(atelier, video);
    }
    // Sous cette limite, chacun a la place : rien à lire.
    if ids.len() <= ACTIONS_ANNULABLES {
        return Ok(());
    }
    let mut gardee = gardees(atelier);
    let lieux = ids.into_iter().rev().map(|id| Lieu { video: video.cloned(), id });
    lieux.enumerate().filter(|(rang, lieu)| !gardee(lieu) || *rang >= ACTIONS_PAR_DOSSIER).try_for_each(|(_, lieu)| retirer(atelier, &lieu))
}

fn retirer(atelier: &Path, lieu: &Lieu) -> Result<(), Erreur> {
    effacer(&morceau(atelier, &lieu.chemin(), Sorte::Fichier)?).map_err(disque)
}

/// Retire toutes les actions d'un dossier, et celui d'une vidéo avec elles.
fn vider(atelier: &Path, video: Option<&Id>) -> Result<(), Erreur> {
    for id in ids(atelier, &dossier(video), ".json")? {
        retirer(atelier, &Lieu { video: video.cloned(), id })?;
    }
    if video.is_none() {
        return Ok(());
    }
    match effacer_dossier(&morceau(atelier, &dossier(video), Sorte::Dossier)?) {
        // Il y reste ce que Régie n'a pas écrit.
        Err(reste) if !matches!(reste.kind(), ErrorKind::DirectoryNotEmpty | ErrorKind::NotFound) => Err(disque(reste)),
        _ => Ok(()),
    }
}

/// 100 actions ou lots au plus par dossier et par auteur, et les dossiers des dernières vidéos touchées. Leur nom les range dans le temps.
pub(super) fn borner(atelier: &Path) -> Result<(), Erreur> {
    raccourcir(atelier, None)?;
    let (gardees, en_trop) = partager(atelier)?;
    gardees.iter().try_for_each(|video| raccourcir(atelier, Some(video)))?;
    en_trop.iter().try_for_each(|video| vider(atelier, Some(video)))
}

pub(crate) fn tout_oublier(atelier: &Path) -> Result<(), Erreur> {
    vider(atelier, None)?;
    videos(atelier)?.iter().try_for_each(|video| vider(atelier, Some(video)))
}
