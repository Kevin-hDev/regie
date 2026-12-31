//! Ce que vaut encore un fichier fabriqué : à jour, dépassé ou perdu, sans le relire à chaque fois qu'on regarde sa vidéo.
use super::trace;
use crate::cache::Cache;
use crate::chemins::resoudre_dans;
use crate::medias::{empreinte_lue, empreinte_retenue};
use crate::programmes::Echec;
use crate::sources::{dans_le_nuage, Trace};
use regie_formats::{EtatPose, Fabrique, Partie, Piste, Repere};
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// Ce qu'on peut se permettre de lire pour répondre.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Lecture {
    /// Pour toute une liste : ce qui est déjà retenu, sinon ce que dit la fiche.
    Vite,
    /// Le fichier entier, la première fois : plusieurs gigaoctets, donc jamais sous le verrou de l'état.
    Entiere,
}

/// `None` : jamais lue, et ce n'est pas le moment.
fn contenu(cache: &Cache, chemin: &Path, trace: Trace, lecture: Lecture) -> Result<Option<String>, Echec> {
    match empreinte_retenue(cache, chemin, trace) {
        None if lecture == Lecture::Entiere => empreinte_lue(cache, chemin, trace, &AtomicBool::new(false)).map(Some),
        retenue => Ok(retenue),
    }
}

/// L'empreinte de tout ce qui change le son : si elle bouge, la version finale est dépassée. Un morceau porte l'empreinte de son
/// contenu : son identifiant suffit. De la vidéo de départ, seul le contenu compte : son dossier peut changer de nom.
pub(crate) fn reglages(depart: &Repere, pistes: &[Piste]) -> String {
    let partie = |p: &Partie| serde_json::json!([p.morceau, p.debut_s, p.depart_s, p.duree_s, p.vitesse, p.garder_hauteur, p.volume, p.fondu_debut_s, p.fondu_fin_s]);
    let mut entendues: Vec<String> = pistes.iter().filter(|p| !p.coupee && !p.parties.is_empty()).map(|p| p.parties.iter().map(partie).collect::<serde_json::Value>().to_string()).collect();
    // Des pistes s'ajoutent : leur ordre ne change rien à ce qu'on entend.
    entendues.sort();
    crate::reperes::empreinte(serde_json::json!([crate::pose::RECETTE, depart.octets, depart.bouts, entendues]).to_string().as_bytes())
}

/// Pour une vidéo montée : `trace` dit tout de son montage.
pub(crate) fn reglages_du_montage(trace: &str) -> String {
    crate::reperes::empreinte(serde_json::json!(["montage", crate::pose::RECETTE, trace]).to_string().as_bytes())
}

/// `source` : son dossier résolu, ou rien si elle est débranchée. `reglages` : ceux du moment, ou rien si la vidéo de départ manque.
/// La première lecture entière d'un fichier que ce Régie n'a pas posé lui-même le parcourt ; les suivantes, non.
pub(crate) fn etat_pose(fabrique: &Fabrique, source: Option<&Path>, reglages: Option<&str>, cache: &Cache, lecture: Lecture) -> EtatPose {
    let d_apres_la_fiche = if reglages == Some(&fabrique.reglages) { EtatPose::AJour } else { EtatPose::Depassee };
    let Some(source) = source else { return d_apres_la_fiche };
    let Ok(place) = resoudre_dans(source, &fabrique.chemin) else { return EtatPose::Perdue };
    let Some(trace) = trace(&place) else { return EtatPose::Perdue };
    if place.metadata().is_ok_and(|m| dans_le_nuage(&m)) {
        return d_apres_la_fiche;
    }
    match contenu(cache, &place, trace, lecture) {
        Ok(None) => d_apres_la_fiche,
        Ok(Some(empreinte)) if fabrique.empreintes.last() == Some(&empreinte) => d_apres_la_fiche,
        Ok(Some(empreinte)) if !fabrique.empreintes.contains(&empreinte) => EtatPose::Perdue,
        // Une version d'avant, ou un disque qui ne répond plus : à refaire, sans dire qu'elle est perdue.
        _ => EtatPose::Depassee,
    }
}
