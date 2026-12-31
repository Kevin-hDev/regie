//! Les paroles d'une vidéo, pour les écrans : ce qui a été entendu, et ce qui empêche d'écouter.
use super::ecouter::{muette, situer};
use super::garder::lire;
use crate::medias::Demande;
use crate::reperes::repere;
use crate::Regie;
use regie_formats::{EcouteVue, Erreur, EtatFichier, Id, ParolesVues, SansEcoute};

pub(crate) fn voir(regie: &Regie, video: &Id) -> Result<ParolesVues, Erreur> {
    let lieux = situer(&regie.etat, &regie.lieux.donnees, video)?;
    let gardees = lire(&lieux.atelier, video)?;
    let (empeche, aujourd_hui) = match lieux.fichier {
        Err(etat) => (Some(SansEcoute::FichierAbsent { etat }), None),
        Ok((chemin, trace)) => {
            let aujourd_hui = repere(&chemin).ok();
            let connu = regie.medias.connaitre(vec![Demande { chemin, trace, video: Some(video.clone()), affiche: false }]).pop().unwrap_or_default();
            let empeche = match connu.mesures {
                _ if connu.en_ecriture => Some(SansEcoute::FichierAbsent { etat: EtatFichier::EnEcriture }),
                Some(mesures) if muette(&mesures) => Some(SansEcoute::SansSon),
                // Pas encore mesurée : elle part se mesurer, et ce sera annoncé.
                _ => None,
            };
            (empeche, aujourd_hui)
        }
    };
    let ecoute = gardees.map(|p| EcouteVue { d_avant: aujourd_hui.is_some_and(|r| r != p.repere), langue: p.langue, ecoutees_le: p.ecoutees_le, phrases: p.phrases });
    Ok(ParolesVues { empeche, ecoute, du_montage: None })
}
