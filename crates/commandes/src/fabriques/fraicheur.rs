//! Ce que vaut encore un fichier fabriqué : à jour, dépassé ou perdu, sans le relire à chaque fois qu'on regarde sa vidéo.
use super::{empreinte, trace};
use crate::cache::{cle, Cache};
use crate::chemins::{lire_borne, resoudre_dans};
use crate::erreurs::remettre;
use crate::programmes::Echec;
use crate::reconnaitre::compose;
use crate::sources::{dans_le_nuage, Trace};
use regie_formats::{EtatPose, Fabrique, Partie, Piste, Repere};
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn cle_retenue(chemin: &Path, trace: Trace) -> String {
    cle("empreinte 1", chemin, trace.octets, trace.modifie)
}

/// Une fiche s'ouvre plus souvent que son fichier ne change : l'empreinte se garde tant que sa taille et sa date tiennent.
pub(super) fn retenir(cache: &Cache, chemin: &Path, trace: Trace, empreinte: &str) {
    if let Err(panne) = cache.fabriquer(&cle_retenue(chemin, trace), "sha256", |sortie| fs::write(sortie, empreinte)) {
        remettre(panne.kind());
    }
}

fn retenue(cache: &Cache, chemin: &Path, trace: Trace) -> Result<String, Echec> {
    if let Some(note) = cache.trouver(&cle_retenue(chemin, trace), "sha256") {
        cache.servi(&note);
        if let Ok(Ok(empreinte)) = lire_borne(&note, 64).map(String::from_utf8) {
            return Ok(empreinte);
        }
    }
    let lue = empreinte(chemin, &AtomicBool::new(false))?;
    retenir(cache, chemin, trace, &lue);
    Ok(lue)
}

/// L'empreinte de tout ce qui change le son : si elle bouge, la version finale est dépassée. Un morceau porte l'empreinte de son
/// contenu : son identifiant suffit.
pub(crate) fn reglages(depart: &str, repere: &Repere, pistes: &[Piste]) -> String {
    let partie = |p: &Partie| serde_json::json!([p.morceau, p.debut_s, p.depart_s, p.duree_s, p.vitesse, p.garder_hauteur, p.volume, p.fondu_debut_s, p.fondu_fin_s]);
    let mut entendues: Vec<String> = pistes.iter().filter(|p| !p.coupee && !p.parties.is_empty()).map(|p| p.parties.iter().map(partie).collect::<serde_json::Value>().to_string()).collect();
    // Des pistes s'ajoutent : leur ordre ne change rien à ce qu'on entend.
    entendues.sort();
    crate::reperes::empreinte(serde_json::json!([crate::pose::RECETTE, compose(depart), repere.octets, repere.bouts, entendues]).to_string().as_bytes())
}

/// `source` : son dossier résolu, ou rien si elle est débranchée. La première lecture d'un fichier que ce Régie n'a pas posé
/// lui-même le parcourt en entier ; les suivantes, non.
pub(crate) fn etat_pose(fabrique: Option<&Fabrique>, source: Option<&Path>, reglages: &str, cache: &Cache) -> EtatPose {
    let Some(fabrique) = fabrique else { return EtatPose::Jamais };
    let d_apres_la_fiche = if fabrique.reglages == reglages { EtatPose::AJour } else { EtatPose::Depassee };
    let Some(source) = source else { return d_apres_la_fiche };
    let Ok(place) = resoudre_dans(source, &fabrique.chemin) else { return EtatPose::Perdue };
    let Some(trace) = trace(&place) else { return EtatPose::Perdue };
    if place.metadata().is_ok_and(|m| dans_le_nuage(&m)) {
        return d_apres_la_fiche;
    }
    match retenue(cache, &place, trace) {
        Ok(empreinte) if fabrique.empreintes.last() == Some(&empreinte) => d_apres_la_fiche,
        Ok(empreinte) if !fabrique.empreintes.contains(&empreinte) => EtatPose::Perdue,
        // Une version d'avant, ou un disque qui ne répond plus : à refaire, sans dire qu'elle est perdue.
        _ => EtatPose::Depassee,
    }
}
