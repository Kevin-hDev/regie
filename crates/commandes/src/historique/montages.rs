//! Le montage d'une vidéo dans l'historique : chaque geste garde celui d'avant en entier.
use super::intention::Ecriture;
use super::Defaire;
use crate::horloge::maintenant;
use crate::montages::{chemin, en_texte, modifiables, trace};
use regie_formats::{Erreur, Id, Montage, VERSION_MONTAGE};
use std::path::Path;

/// `voulu` absent : le montage s'en va. Sa révision suit toujours celle du disque : revenu en arrière, il est quand même un montage de plus.
pub(super) fn poser(racine: &Path, video: Id, voulu: Option<Box<Montage>>) -> Result<(Ecriture, Defaire), Erreur> {
    let avant = modifiables(racine, &video)?;
    let revision = avant.as_ref().map_or(0, |m| m.revision).saturating_add(1);
    let apres = voulu.map(|m| Montage { version: VERSION_MONTAGE, revision, modifie_le: maintenant(), ..*m });
    let ecriture = Ecriture::new(racine, chemin(&video), apres.as_ref().map(en_texte).transpose()?)?;
    Ok((ecriture, Defaire::Montage { video, avant: avant.map(Box::new), apres: apres.as_ref().map(trace).transpose()? }))
}
