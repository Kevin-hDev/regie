//! Où se range chaque action : `historique/<vidéo>/` quand tout ce qu'elle défait est à une seule vidéo, `historique/` sinon.
use super::{Defaire, Entree};
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer, effacer_dossier};
use crate::erreurs::disque;
use crate::fiches::{ids, sous_dossiers};
use regie_formats::bornes::{ACTIONS_ANNULABLES, HISTORIQUES_VIDEOS};
use regie_formats::{Auteur, Erreur, Id};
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

/// Aucun geste de l'utilisateur dans ce dossier. Ce qui ne se lit pas compte pour l'un des siens.
fn rien_que_l_ia(atelier: &Path, video: &Id) -> bool {
    let de_l_ia = |id: Id| tete(atelier, &Lieu { video: Some(video.clone()), id }).is_some_and(|e| e.par == Auteur::Ia);
    ids(atelier, &dossier(Some(video)), ".json").is_ok_and(|ids| ids.into_iter().rev().all(de_l_ia))
}

/// Les vidéos dont l'historique se garde, puis les autres. Celles où seule une IA a écrit ont leurs propres places :
/// en passant sur douze vidéos, elle effacerait sinon tout ce que l'utilisateur peut annuler ailleurs.
fn partager(atelier: &Path) -> Result<(Vec<Id>, Vec<Id>), Erreur> {
    let (mut les_siennes, mut celles_de_l_ia) = (0, 0);
    Ok(videos(atelier)?.into_iter().partition(|video| {
        let places = if rien_que_l_ia(atelier, video) { &mut celles_de_l_ia } else { &mut les_siennes };
        *places += 1;
        *places <= HISTORIQUES_VIDEOS
    }))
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
        lieux.extend(ids.into_iter().rev().take(ACTIONS_ANNULABLES).map(|id| Lieu { video: video.clone(), id }));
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

/// Celles qu'une nouvelle action au même endroit fait oublier.
pub(super) fn annulees(atelier: &Path, video: Option<&Id>) -> Result<Vec<Lieu>, Erreur> {
    let toutes = ids(atelier, &dossier(video), ".json")?;
    Ok(toutes.into_iter().map(|id| Lieu { video: video.cloned(), id }).filter(|lieu| annulee(atelier, lieu).is_some()).collect())
}

/// Ne laisse que les dernières actions d'un dossier, et retire celui d'une vidéo s'il n'y reste rien.
fn vider(atelier: &Path, video: Option<&Id>, gardees: usize) -> Result<(), Erreur> {
    let ids = ids(atelier, &dossier(video), ".json")?;
    let en_trop = ids.len().saturating_sub(gardees);
    for id in ids.iter().take(en_trop) {
        effacer(&morceau(atelier, &Lieu { video: video.cloned(), id: id.clone() }.chemin(), Sorte::Fichier)?).map_err(disque)?;
    }
    if video.is_none() || en_trop < ids.len() {
        return Ok(());
    }
    match effacer_dossier(&morceau(atelier, &dossier(video), Sorte::Dossier)?) {
        // Il y reste ce que Régie n'a pas écrit.
        Err(reste) if !matches!(reste.kind(), ErrorKind::DirectoryNotEmpty | ErrorKind::NotFound) => Err(disque(reste)),
        _ => Ok(()),
    }
}

/// 100 actions au plus par dossier, et les dossiers des dernières vidéos touchées. Leur nom les range dans le temps.
pub(super) fn borner(atelier: &Path) -> Result<(), Erreur> {
    vider(atelier, None, ACTIONS_ANNULABLES)?;
    let (gardees, en_trop) = partager(atelier)?;
    gardees.iter().try_for_each(|video| vider(atelier, Some(video), ACTIONS_ANNULABLES))?;
    en_trop.iter().try_for_each(|video| vider(atelier, Some(video), 0))
}

pub(crate) fn tout_oublier(atelier: &Path) -> Result<(), Erreur> {
    vider(atelier, None, 0)?;
    videos(atelier)?.iter().try_for_each(|video| vider(atelier, Some(video), 0))
}
