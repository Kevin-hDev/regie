//! Ce que la fiche d'une vidéo dit de sa pose : d'où elle part, et ce qu'elle vaut encore.
use crate::cache::Cache;
use crate::chemins::resoudre_dans;
use crate::etat::Sources;
use crate::fabriques::fraicheur::{etat_pose, reglages, reglages_du_montage, Lecture};
use crate::montages::MontageResume;
use crate::reconnaitre::compose;
use crate::reperes::repere;
use crate::sources::dans_le_nuage;
use regie_formats::{ChoixMusique, EtatPose, Fiche, Id, Repere, Role};
use std::collections::BTreeMap;
use std::path::Path;

/// La vidéo sans la musique de Régie. Quand c'est la version finale qui se regarde, elle porte déjà cette musique : une pose
/// ne repart jamais d'elle.
pub(crate) fn depart(fiche: &Fiche) -> Option<&str> {
    let finale = fiche.fabriques.get(&Role::Finale);
    let fabriquee = |chemin: &str| finale.is_some_and(|f| compose(&f.chemin) == compose(chemin));
    let regardee = fiche.pieces.get(&Role::Regarder)?.chemin.as_str();
    if fabriquee(regardee) { finale?.depart.as_deref().filter(|depart| !fabriquee(depart)) } else { Some(regardee) }
}

/// Le dossier où ranger ce qui se fabrique pour cette vidéo : celui de son fichier, sinon le sien. Relatif à la source, vide à sa racine.
pub(crate) fn a_cote<'f>(fiche: &'f Fiche, sources: &Sources) -> &'f str {
    let film = depart(fiche).filter(|chemin| sources.fichier(fiche, chemin).is_ok());
    film.map_or(&fiche.dossier, |chemin| chemin.rsplit_once('/').map_or("", |(dossier, _)| dossier))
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

/// L'empreinte de chaque montage ; vide pour un illisible, qu'aucune version finale ne porte.
pub(crate) fn traces<'a>(montages: impl IntoIterator<Item = (&'a Id, &'a MontageResume)>) -> BTreeMap<Id, String> {
    let trace = |resume: &MontageResume| match resume {
        MontageResume::Lu { trace, .. } => trace.clone(),
        MontageResume::Illisible => String::new(),
    };
    montages.into_iter().map(|(video, resume)| (video.clone(), trace(resume))).collect()
}

/// `montage` : l'empreinte du sien, s'il en a un. `source` : son dossier résolu, ou rien si elle est débranchée.
pub(crate) fn etat(fiche: &Fiche, montage: Option<&str>, source: Option<&Path>, cache: &Cache, lecture: Lecture) -> EtatPose {
    let Some(fabrique) = fiche.fabriques.get(&Role::Finale) else { return EtatPose::Jamais };
    // Gardées dans la fiche, les pistes ne comptent plus quand l'utilisateur n'en veut plus.
    let pistes = if fiche.musique.choix == ChoixMusique::Ici { &fiche.musique.pistes[..] } else { &[] };
    let reglages = match montage {
        Some(trace) => Some(reglages_du_montage(trace)),
        None => repere_du_depart(fiche, source, lecture).map(|repere| reglages(&repere, pistes)),
    };
    etat_pose(fabrique, source, reglages.as_deref(), cache, lecture)
}
