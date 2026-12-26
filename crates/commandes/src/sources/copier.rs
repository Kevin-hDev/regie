//! Copier dans « Mes vidéos » ce qu'on dépose, un dossier par vidéo : à côté d'abord, hors du verrou ; sous son nom ensuite, sans
//! jamais rien écraser.
use super::ajouter::{trop_de_videos, RIEN};
use super::dossier_video::DossierVideo;
use super::dupliquer::{departs, dupliquer, nommer, Depart, Posees};
use super::lieux::{dossier_de_l_atelier, noter, source_de_l_atelier};
use super::proposition::Unite;
use super::rapprocher::nouvelle;
use super::releve::Fichier;
use super::reperes::Reperes;
use crate::atelier::{self, D_UNE_VIDEO, MES_VIDEOS, MONTAGE};
use crate::ecriture::{effacer_les_restes, nom_a_cote, pas};
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::noms::nettoyer;
use crate::reconnaitre::titre;
use crate::Regie;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{Bilan, CodeErreur, Erreur, Evenement, GenreTravail, Role};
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
        let dossier = dossier_de_l_atelier(atelier::lieu(&racine), MES_VIDEOS)?;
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

fn ranger(regie: &Regie, racine: &Path, dossier: &Path, departs: &[Depart], posees: Posees) -> Result<Bilan, Erreur> {
    let donnees = &regie.lieux.donnees;
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(donnees)?;
    if atelier.racine != racine {
        return Err(refus(CodeErreur::ChangeAilleurs, "Tu as changé de dossier de Régie pendant la copie. Dépose à nouveau tes fichiers."));
    }
    verifier_la_place(atelier.fiches.par_id.len(), departs.len())?;
    let (source, connue) = source_de_l_atelier(&mut etat, donnees, dossier)?;
    noter(&mut etat, donnees, &source.id, dossier)?;
    let atelier = etat.atelier(donnees)?;
    let mut reperes = Reperes::new(dossier.to_owned());
    // Les fichiers repris avant leurs dossiers, qui ne s'effacent que vides : dans l'ordre inverse de ces deux lignes.
    let mut crees = Vec::with_capacity(departs.len());
    let mut posees = posees;
    let mut changements = Vec::with_capacity(departs.len() + 1);
    for (depart, copie) in departs.iter().zip(&mut posees.0) {
        let titre = titre(depart.nom.rsplit_once('.').map_or(depart.nom.as_str(), |(souche, _)| souche));
        let cree = DossierVideo::creer(atelier, &source, dossier, &nettoyer(&titre), &D_UNE_VIDEO).map_err(disque)?;
        let range = dossier.join(&cree.nom).join(MONTAGE);
        crees.push(cree);
        pas().and_then(|()| nommer(depart, copie, &range, |_| false).map(|place| *copie = place)).map_err(disque)?;
        let fichier = Fichier::lire(dossier, copie).ok_or_else(fichier_introuvable)?;
        let unite = Unite { dossier: &crees[crees.len() - 1].nom, titre, pieces: BTreeMap::from([(Role::Regarder, &fichier)]), fichiers: vec![&fichier] };
        let fiche = nouvelle(&source.id, &unite, &mut reperes);
        changements.push(Changement::Fiche(fiche.id.clone(), Some(Box::new(fiche))));
    }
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
        crees.iter_mut().for_each(DossierVideo::garder);
    }
    inscrite?;
    etat.annonces.push(Evenement::Atelier);
    regie.medias.reprendre();
    Ok(Bilan { ajoutees: departs.len() as u32, ..RIEN })
}
