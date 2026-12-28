//! Où se range chaque action : `historique/<vidéo>/` quand tout ce qu'elle défait est à une seule vidéo, `historique/` sinon.
use super::places::{de_la_derniere, gardees, partager, MAINS};
use super::{Defaire, Entree};
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer, effacer_dossier};
use crate::erreurs::disque;
use crate::fiches::{ids, sous_dossiers};
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTIONS_PAR_DOSSIER};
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

/// Celles qu'il range, triées.
pub(super) fn ids_de(atelier: &Path, video: Option<&Id>) -> Result<Vec<Id>, Erreur> {
    ids(atelier, &dossier(video), ".json")
}

/// Ce qui ne se lit pas compte pour un geste de l'utilisateur.
pub(super) fn de_l_ia(atelier: &Path, lieu: &Lieu) -> bool {
    tete(atelier, lieu).is_some_and(|e| e.par == Auteur::Ia)
}

/// Les actions d'une vidéo, ou toutes ; la plus récente d'abord. Aucune n'est lue en entier.
pub(super) fn lieux(atelier: &Path, video: Option<&Id>) -> Result<Vec<Lieu>, Erreur> {
    let dossiers = match video {
        Some(video) => vec![Some(video.clone())],
        None => std::iter::once(None).chain(partager(atelier)?.0.into_iter().map(Some)).collect(),
    };
    let mut lieux = Vec::new();
    for video in dossiers {
        let ids = de_la_derniere(ids_de(atelier, video.as_ref())?);
        // Un dossier borné n'en a jamais plus : personne n'y perd ses places. Un dossier venu d'ailleurs n'a pas de limite.
        lieux.extend(ids.into_iter().take(MAINS * ACTIONS_PAR_DOSSIER).map(|id| Lieu { video: video.clone(), id }));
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
    Ok(ids_de(atelier, video)?.into_iter().map(|id| Lieu { video: video.cloned(), id }).filter(|lieu| tete(atelier, lieu).is_some_and(|e| oubliable(&e))).collect())
}

fn oubliable(entree: &Entree) -> bool {
    entree.annulee.is_some() && !(entree.par == Auteur::Utilisateur && entree.annulee_par == Some(Auteur::Ia))
}

/// Ne laisse que les dernières actions d'un dossier, et retire celui d'une vidéo s'il est vide.
fn raccourcir(atelier: &Path, video: Option<&Id>) -> Result<(), Erreur> {
    let ids = ids_de(atelier, video)?;
    if ids.is_empty() {
        return vider(atelier, video);
    }
    // Sous cette limite, chacun a la place : rien à lire.
    if ids.len() <= ACTIONS_ANNULABLES {
        return Ok(());
    }
    let lieux: Vec<Lieu> = ids.into_iter().rev().map(|id| Lieu { video: video.cloned(), id }).collect();
    let mut gardees = gardees(atelier, lieux.clone(), ACTIONS_PAR_DOSSIER).into_iter().peekable();
    lieux.iter().filter(|lieu| gardees.next_if_eq(lieu).is_none()).try_for_each(|lieu| retirer(atelier, lieu))
}

fn retirer(atelier: &Path, lieu: &Lieu) -> Result<(), Erreur> {
    effacer(&morceau(atelier, &lieu.chemin(), Sorte::Fichier)?).map_err(disque)
}

/// Retire toutes les actions d'un dossier, et celui d'une vidéo avec elles.
fn vider(atelier: &Path, video: Option<&Id>) -> Result<(), Erreur> {
    for id in ids_de(atelier, video)? {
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

/// 100 actions ou lots au plus par dossier et par auteur, et les dossiers des dernières vidéos touchées par chacun.
pub(super) fn borner(atelier: &Path) -> Result<(), Erreur> {
    raccourcir(atelier, None)?;
    let (gardees, en_trop) = partager(atelier)?;
    gardees.iter().try_for_each(|video| raccourcir(atelier, Some(video)))?;
    en_trop.iter().try_for_each(|video| vider(atelier, Some(video)))
}

pub(crate) fn tout_oublier(atelier: &Path) -> Result<(), Erreur> {
    vider(atelier, None)?;
    sous_dossiers(atelier, RACINE)?.iter().try_for_each(|video| vider(atelier, Some(video)))
}
