//! Copier dans `Videos/` ce qu'on dépose : à côté d'abord, hors du verrou ; sous son nom ensuite, sans jamais rien écraser.
use super::ajouter::{trop_de_videos, RIEN};
use super::dupliquer::{departs, dupliquer, nommer, Depart, Posees};
use super::lieux::{dossier_de_l_atelier, noter, source_de_l_atelier};
use super::proposition::Unite;
use super::rapprocher::nouvelle;
use super::releve::Fichier;
use super::reperes::Reperes;
use crate::atelier::VIDEOS;
use crate::ecriture::{effacer_les_restes, nom_a_cote, pas};
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::reconnaitre::titre;
use crate::Regie;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{Bilan, CodeErreur, Decoupe, Erreur, Evenement, GenreTravail, Role};
use std::collections::BTreeMap;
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
        let dossier = dossier_de_l_atelier(&racine, VIDEOS)?;
        effacer_les_restes(&dossier).map_err(disque)?;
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

fn ranger(regie: &Regie, racine: &Path, dossier: &Path, departs: &[Depart], mut posees: Posees) -> Result<Bilan, Erreur> {
    let donnees = &regie.lieux.donnees;
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(donnees)?;
    if atelier.racine != racine {
        return Err(refus(CodeErreur::ChangeAilleurs, "Tu as changé de dossier de Régie pendant la copie. Dépose à nouveau tes fichiers."));
    }
    verifier_la_place(atelier.fiches.par_id.len(), departs.len())?;
    let (source, connue) = source_de_l_atelier(&mut etat, donnees, dossier, VIDEOS, Decoupe::Fichier)?;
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
