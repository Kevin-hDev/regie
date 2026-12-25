//! Les paroles d'une vidéo dans l'historique : une écoute garde celles d'avant en entier, une correction ne garde que sa phrase.
use super::intention::Ecriture;
use super::Defaire;
use crate::paroles::{chemin, en_ordre, en_texte, modifiables, phrase_changee, place, trace, Geste};
use regie_formats::{Erreur, Id, Paroles};
use std::path::Path;

/// Celles d'avant se relisent ici, au moment d'écrire : une phrase corrigée pendant une écoute se retrouve à l'annulation.
pub(super) fn poser(racine: &Path, video: Id, geste: Geste) -> Result<(Ecriture, Defaire), Erreur> {
    let sur_disque = modifiables(racine, &video)?;
    let revision = sur_disque.as_ref().map_or(0, |p| p.revision).saturating_add(1);
    let fichier = chemin(&video);
    let (apres, defaire) = match geste {
        Geste::Tout(voulues) => {
            let apres = voulues.map(|p| en_ordre(Paroles { revision, ..*p }));
            let trace = apres.as_ref().map(trace).transpose()?;
            (apres, Defaire::Paroles { video, avant: sur_disque.map(Box::new), apres: trace })
        }
        Geste::Phrase { ecoutee_le, rang, avant, apres } => {
            let mut paroles = sur_disque.ok_or_else(phrase_changee)?;
            let ici = place(&paroles, &ecoutee_le, rang, avant.as_ref(), apres.as_ref()).ok_or_else(phrase_changee)?;
            paroles.phrases.splice(ici, apres.clone());
            paroles.revision = revision;
            (Some(paroles), Defaire::Phrase { video, ecoutee_le, rang, avant, apres })
        }
    };
    Ok((Ecriture::new(racine, fichier, apres.as_ref().map(en_texte).transpose()?)?, defaire))
}
