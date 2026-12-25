//! Ce que la fiche d'une vidéo dit de sa pose : d'où elle part, et ce qu'elle vaut encore.
use crate::cache::Cache;
use crate::chemins::resoudre_dans;
use crate::fabriques::fraicheur::{etat_pose, reglages, Lecture};
use crate::reconnaitre::compose;
use crate::reperes::repere;
use crate::sources::dans_le_nuage;
use regie_formats::{ChoixMusique, EtatPose, Fiche, Repere, Role};
use std::path::Path;

/// La vidéo sans la musique de Régie. Quand c'est la version finale qui se regarde, elle porte déjà cette musique : une pose
/// ne repart jamais d'elle.
pub(crate) fn depart(fiche: &Fiche) -> Option<&str> {
    let finale = fiche.fabriques.get(&Role::Finale);
    let fabriquee = |chemin: &str| finale.is_some_and(|f| compose(&f.chemin) == compose(chemin));
    let regardee = fiche.pieces.get(&Role::Regarder)?.chemin.as_str();
    if fabriquee(regardee) { finale?.depart.as_deref().filter(|depart| !fabriquee(depart)) } else { Some(regardee) }
}

/// Sur le disque plutôt que dans la fiche, qui ne le relit qu'avec tout le dossier. Resté en ligne, le lire le téléchargerait.
fn repere_du_depart(fiche: &Fiche, source: Option<&Path>, lecture: Lecture) -> Option<Repere> {
    let depart = depart(fiche)?;
    let note = fiche.pieces.get(&Role::Regarder).filter(|p| p.chemin == depart).map(|p| &p.repere);
    if let (Lecture::Vite, Some(note)) = (lecture, note) {
        return Some(note.clone());
    }
    let fichier = source.and_then(|s| resoudre_dans(s, depart).ok()).filter(|f| f.metadata().is_ok_and(|m| m.is_file() && !dans_le_nuage(&m)));
    fichier.and_then(|f| repere(&f).ok()).or_else(|| note.cloned())
}

/// `source` : son dossier résolu, ou rien si elle est débranchée.
pub(crate) fn etat(fiche: &Fiche, source: Option<&Path>, cache: &Cache, lecture: Lecture) -> EtatPose {
    let Some(fabrique) = fiche.fabriques.get(&Role::Finale) else { return EtatPose::Jamais };
    // Gardées dans la fiche, les pistes ne comptent plus quand l'utilisateur n'en veut plus.
    let pistes = if fiche.musique.choix == ChoixMusique::Ici { &fiche.musique.pistes[..] } else { &[] };
    let reglages = repere_du_depart(fiche, source, lecture).map(|repere| reglages(&repere, pistes));
    etat_pose(fabrique, source, reglages.as_deref(), cache, lecture)
}
