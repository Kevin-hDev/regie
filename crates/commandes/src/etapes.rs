//! Les quatre listes toutes faites, et ce qui manque à une vidéo.
use regie_langues::dit;
use regie_formats::{ChoixMusique, Etape, EtapeListe, EtatPose, EtatRetour, Exigence, Fiche, Id, ListeEtapes, Manquant, Modele, Role};

use Exigence::{AucunRetour, Controle, Couverture, Legende, Musique, Script, Video};

type Brouillon = Vec<(&'static str, &'static str, &'static [Exigence])>;

const FINITION: &[Exigence] = &[Musique, Couverture, Legende, AucunRetour];

fn brouillon(modele: Modele) -> Brouillon {
    let (idee, script) = (("idee", dit!("Idée"), &[][..]), ("script", dit!("Script"), &[Script][..]));
    let (finition, prete) = (("finition", dit!("Finition"), FINITION), ("prete", dit!("Prête"), &[][..]));
    match modele {
        Modele::VideoCourte => vec![idee, script, ("tournage-montage", dit!("Tournage et montage"), &[Video]), finition, prete],
        Modele::VideoLongue => vec![idee, script, ("tournage", dit!("Tournage"), &[Video]), ("montage", dit!("Montage"), &[Video]), finition, prete],
        Modele::Podcast => vec![idee, ("preparation", dit!("Préparation"), &[Script]), ("enregistrement", dit!("Enregistrement"), &[Video]), finition, prete],
        Modele::Vide => vec![("a-faire", dit!("À finir"), &[]), prete],
    }
}

fn id(texte: &str) -> Option<Id> {
    Id::try_from(texte.to_owned()).ok()
}

pub(crate) fn listes(modele: Modele) -> Vec<ListeEtapes> {
    let (cle, nom) = match modele {
        Modele::VideoCourte => ("video-courte", dit!("Vidéo courte")),
        Modele::VideoLongue => ("video-longue", dit!("Vidéo longue")),
        Modele::Podcast => ("podcast", dit!("Podcast")),
        Modele::Vide => ("vide", dit!("Vide")),
    };
    let etapes = brouillon(modele).into_iter().filter_map(|(cle, nom, exigences)| Some(EtapeListe { id: id(cle)?, nom: nom.into(), exigences: exigences.to_vec() })).collect();
    id(cle).map(|id| ListeEtapes { id, nom: nom.into(), etapes }).into_iter().collect()
}

/// La liste et le rang de l'étape, si la vidéo est en cours à une étape qui existe.
pub(crate) fn place<'a>(etape: &Etape, listes: &'a [ListeEtapes]) -> Option<(&'a ListeEtapes, usize)> {
    let Etape::EnCours { liste, etape } = etape else { return None };
    let liste = listes.iter().find(|l| l.id == *liste)?;
    Some((liste, liste.etapes.iter().position(|e| e.id == *etape)?))
}

fn remplie(fiche: &Fiche, exigence: Exigence, Constate { pose, ecrit, prete, montage }: Constate) -> bool {
    let a = |role| fiche.pieces.contains_key(&role);
    match exigence {
        Video => a(Role::Regarder) || a(Role::Finale),
        Script => a(Role::Script) && ecrit,
        Couverture => a(Role::Couverture),
        Legende => a(Role::Legende) || !fiche.legendes.is_empty(),
        // La musique vit dans le montage.
        Musique => montage || match fiche.musique.choix {
            ChoixMusique::Sans | ChoixMusique::DejaDedans | ChoixMusique::DansLeReseau => true,
            ChoixMusique::Ici => pose == EtatPose::AJour,
            ChoixMusique::AChoisir => false,
        },
        AucunRetour => fiche.retours.iter().all(|r| r.etat != EtatRetour::Ouvert),
        Controle => prete,
    }
}

/// L'étape où elle est, ou l'une de celles qui suivent, le demande.
fn demande(fiche: &Fiche, listes: &[ListeEtapes], exigence: Exigence) -> bool {
    place(&fiche.etape, listes).is_some_and(|(liste, rang)| liste.etapes.iter().skip(rang).any(|e| e.exigences.contains(&exigence)))
}

/// Le contrôle ne se calcule que là.
pub(crate) fn a_controler(fiche: &Fiche, listes: &[ListeEtapes]) -> bool {
    demande(fiche, listes, Controle)
}

/// Le script ne se regarde que là.
pub(crate) fn a_ecrire(fiche: &Fiche, listes: &[ListeEtapes]) -> bool {
    demande(fiche, listes, Script)
}

/// Ce que la fiche seule ne dit pas.
#[derive(Clone, Copy)]
pub(crate) struct Constate {
    pub pose: EtatPose,
    /// Son fichier script n'est pas vide.
    pub ecrit: bool,
    /// Rien à reprendre au contrôle.
    pub prete: bool,
    pub montage: bool,
}

/// Rien hors d'une vidéo en cours : ce qui est à trier, publié ou abandonné ne réclame rien.
pub(crate) fn manquants(fiche: &Fiche, listes: &[ListeEtapes], constate: Constate) -> Vec<Manquant> {
    let Some((liste, rang)) = place(&fiche.etape, listes) else { return Vec::new() };
    liste.etapes.iter().enumerate().skip(rang).flat_map(|(i, etape)| etape.exigences.iter().filter(|&&e| !remplie(fiche, e, constate)).map(move |&quoi| Manquant { quoi, etape: etape.id.clone(), maintenant: i == rang })).collect()
}
