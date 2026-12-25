//! Les quatre listes toutes faites, et ce qui manque à une vidéo.
use regie_formats::{ChoixMusique, Etape, EtapeListe, EtatPose, EtatRetour, Exigence, Fiche, Id, ListeEtapes, Manquant, Modele, Role};

use Exigence::{AucunRetour, Controle, Couverture, Legende, Musique, Script, Video};

type Brouillon = &'static [(&'static str, &'static str, &'static [Exigence])];

const FINITION: &[Exigence] = &[Musique, Couverture, Legende, AucunRetour];
const COURTE: Brouillon = &[("idee", "Idée", &[]), ("script", "Script", &[Script]), ("tournage-montage", "Tournage et montage", &[Video]), ("finition", "Finition", FINITION), ("prete", "Prête", &[])];
const LONGUE: Brouillon = &[("idee", "Idée", &[]), ("script", "Script", &[Script]), ("tournage", "Tournage", &[Video]), ("montage", "Montage", &[Video]), ("finition", "Finition", FINITION), ("prete", "Prête", &[])];
const PODCAST: Brouillon = &[("idee", "Idée", &[]), ("preparation", "Préparation", &[Script]), ("enregistrement", "Enregistrement", &[Video]), ("finition", "Finition", FINITION), ("prete", "Prête", &[])];
const VIDE: Brouillon = &[("a-faire", "À faire", &[]), ("prete", "Prête", &[])];

fn id(texte: &str) -> Option<Id> {
    Id::try_from(texte.to_owned()).ok()
}

pub(crate) fn listes(modele: Modele) -> Vec<ListeEtapes> {
    let (cle, nom, brouillon) = match modele {
        Modele::VideoCourte => ("video-courte", "Vidéo courte", COURTE),
        Modele::VideoLongue => ("video-longue", "Vidéo longue", LONGUE),
        Modele::Podcast => ("podcast", "Podcast", PODCAST),
        Modele::Vide => ("vide", "Vide", VIDE),
    };
    let etapes = brouillon.iter().filter_map(|&(cle, nom, exigences)| Some(EtapeListe { id: id(cle)?, nom: nom.into(), exigences: exigences.to_vec() })).collect();
    id(cle).map(|id| ListeEtapes { id, nom: nom.into(), etapes }).into_iter().collect()
}

/// La liste et le rang de l'étape, si la vidéo est en cours à une étape qui existe.
pub(crate) fn place<'a>(etape: &Etape, listes: &'a [ListeEtapes]) -> Option<(&'a ListeEtapes, usize)> {
    let Etape::EnCours { liste, etape } = etape else { return None };
    let liste = listes.iter().find(|l| l.id == *liste)?;
    Some((liste, liste.etapes.iter().position(|e| e.id == *etape)?))
}

fn remplie(fiche: &Fiche, exigence: Exigence, pose: EtatPose, prete: bool) -> bool {
    let a = |role| fiche.pieces.contains_key(&role);
    match exigence {
        Video => a(Role::Regarder) || a(Role::Finale),
        Script => a(Role::Script),
        Couverture => a(Role::Couverture),
        Legende => a(Role::Legende) || !fiche.legendes.is_empty(),
        Musique => match fiche.musique.choix {
            ChoixMusique::Sans | ChoixMusique::DejaDedans | ChoixMusique::DansLeReseau => true,
            ChoixMusique::Ici => pose == EtatPose::AJour,
            ChoixMusique::AChoisir => false,
        },
        AucunRetour => fiche.retours.iter().all(|r| r.etat != EtatRetour::Ouvert),
        Controle => prete,
    }
}

/// L'étape où elle est, ou l'une de celles qui suivent, demande le contrôle : il ne se calcule que là.
pub(crate) fn a_controler(fiche: &Fiche, listes: &[ListeEtapes]) -> bool {
    place(&fiche.etape, listes).is_some_and(|(liste, rang)| liste.etapes.iter().skip(rang).any(|e| e.exigences.contains(&Controle)))
}

/// Rien hors d'une vidéo en cours : ce qui est à trier, publié ou abandonné ne réclame rien. `prete` : ce que dit le contrôle.
pub(crate) fn manquants(fiche: &Fiche, listes: &[ListeEtapes], pose: EtatPose, prete: bool) -> Vec<Manquant> {
    let Some((liste, rang)) = place(&fiche.etape, listes) else { return Vec::new() };
    liste.etapes.iter().enumerate().skip(rang).flat_map(|(i, etape)| etape.exigences.iter().filter(|&&e| !remplie(fiche, e, pose, prete)).map(move |&quoi| Manquant { quoi, etape: etape.id.clone(), maintenant: i == rang })).collect()
}
