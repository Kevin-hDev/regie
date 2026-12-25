//! Copier dans `Videos/` ce qu'on dépose : à côté d'abord, hors du verrou ; sous son nom ensuite, sans jamais rien écraser.
use super::ajouter::{trop_de_videos, RIEN};
use super::dupliquer::{departs, dupliquer, nommer, Depart, Posees};
use super::lieux::{noter, place_pour_une_source};
use super::proposition::Unite;
use super::rapprocher::nouvelle;
use super::releve::Fichier;
use super::reperes::Reperes;
use crate::atelier::VIDEOS;
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer_les_restes, nom_a_cote, pas};
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::etat::Etat;
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::horloge::nouvel_id;
use crate::reconnaitre::titre;
use crate::Regie;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{Bilan, CodeErreur, Decoupe, Erreur, Evenement, Fiche, GenreTravail, Role, Source};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub(crate) fn copier(regie: &Regie, lieux: &[String]) -> Result<Bilan, Erreur> {
    let (departs, racine) = {
        let mut etat = regie.etat()?;
        let chemins = lieux.iter().map(|l| etat.autorisations.exiger(l)).collect::<Result<Vec<_>, _>>()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let departs = departs(chemins)?;
        // Dit avant de copier des gigaoctets, et vérifié à nouveau après.
        verifier_la_place(atelier.fiches.par_id.len(), departs.len())?;
        (departs, atelier.racine.clone())
    };
    regie.travaux.sur_place(GenreTravail::Copie, |suivi| {
        let dossier = morceau(&racine, VIDEOS, Sorte::Dossier)?;
        fs::create_dir_all(&dossier).and_then(|()| effacer_les_restes(&dossier)).map_err(disque)?;
        let dossier = dossier.canonicalize().map_err(disque)?;
        let total: u64 = departs.iter().map(|d| d.trace.octets).sum();
        let (mut faits, mut posees) = (0, Posees::default());
        for depart in &departs {
            posees.0.push(nom_a_cote(&dossier));
            dupliquer(depart, &posees.0[posees.0.len() - 1], |morceau| {
                faits += morceau.len() as u64;
                suivi.avancer(faits as f64 / total.max(1) as f64);
                suivi.continuer()
            })?;
        }
        ranger(regie, &racine, &dossier, &departs, posees)
    })
}

fn verifier_la_place(suivies: usize, nouvelles: usize) -> Result<(), Erreur> {
    if suivies + nouvelles > VIDEOS_MAX { Err(trop_de_videos()) } else { Ok(()) }
}

/// La source `Videos` de l'atelier ; `false` si elle n'existe pas encore.
fn source_des_copies(etat: &mut Etat, donnees: &Path, dossier: &Path) -> Result<(Source, bool), Erreur> {
    let emplacements = etat.reglages.emplacements().clone();
    let atelier = etat.atelier(donnees)?;
    let ici = |s: &&Source| emplacements.get(&s.id).and_then(|l| Path::new(l).canonicalize().ok()).is_some_and(|l| l == dossier);
    // Créée par un autre ordinateur, elle n'a pas encore d'emplacement sur celui-ci : ses fichiers la font reconnaître.
    let fiches = &atelier.fiches.par_id;
    let venue_d_ailleurs = |s: &&Source| {
        let est_la = |f: &Fiche| f.source == s.id && f.pieces.values().any(|p| dossier.join(&p.chemin).is_file());
        !emplacements.contains_key(&s.id) && s.nom == VIDEOS && fiches.values().any(est_la)
    };
    let connue = atelier.fiche.sources.iter().find(ici).or_else(|| atelier.fiche.sources.iter().find(venue_d_ailleurs)).cloned();
    if let Some(source) = connue {
        return Ok((source, true));
    }
    place_pour_une_source(atelier)?;
    Ok((Source { id: nouvel_id(), nom: VIDEOS.into(), decoupe: Decoupe::Fichier, ignores: Vec::new() }, false))
}

fn ranger(regie: &Regie, racine: &Path, dossier: &Path, departs: &[Depart], mut posees: Posees) -> Result<Bilan, Erreur> {
    let donnees = &regie.lieux.donnees;
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(donnees)?;
    if atelier.racine != racine {
        return Err(refus(CodeErreur::ChangeAilleurs, "Tu as changé de dossier de Régie pendant la copie. Dépose à nouveau tes fichiers."));
    }
    verifier_la_place(atelier.fiches.par_id.len(), departs.len())?;
    let (source, connue) = source_des_copies(&mut etat, donnees, dossier)?;
    noter(&mut etat, donnees, &source.id, dossier)?;
    let mut reperes = Reperes::new(dossier.to_owned());
    let mut changements = Vec::with_capacity(departs.len() + 1);
    for (depart, copie) in departs.iter().zip(&mut posees.0) {
        pas().map_err(disque)?;
        *copie = nommer(depart, copie, dossier).map_err(disque)?;
        let fichier = Fichier::lire(dossier, copie).ok_or_else(fichier_introuvable)?;
        let unite = Unite { dossier: "", titre: titre(fichier.souche()), pieces: BTreeMap::from([(Role::Regarder, &fichier)]), fichiers: vec![&fichier] };
        let fiche = nouvelle(&source.id, &unite, &mut reperes);
        changements.push(Changement::Fiche(fiche.id.clone(), Some(Box::new(fiche))));
    }
    let atelier = etat.atelier(donnees)?;
    if !connue {
        let mut voulu = atelier.fiche.clone();
        voulu.sources.push(source);
        changements.push(Changement::Atelier(Box::new(voulu)));
    }
    let quoi = if departs.len() == 1 { "Vidéo copiée".into() } else { format!("{} vidéos copiées", departs.len()) };
    let inscrite = inscrire(atelier, Entree::nouvelle(quoi, None, Vec::new()), changements);
    // Notées, même si l'écriture des fiches s'est arrêtée au milieu : elles se finiront, et leurs fichiers doivent être là.
    if inscrite.is_ok() || en_suspens(atelier) {
        posees.0.clear();
    }
    inscrite?;
    etat.annonces.push(Evenement::Atelier);
    regie.medias.reprendre();
    Ok(Bilan { ajoutees: departs.len() as u32, ..RIEN })
}
