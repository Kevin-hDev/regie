//! Les paroles d'une vidéo montée. Ses sous-titres passent devant l'écoute de la vidéo de départ : ils suivent les coupes, et leurs
//! instants sont ceux du montage.
use super::garder::lire;
use super::sous_titres::phrases_vues;
use crate::{paroles, Regie};
use regie_formats::{Erreur, Id, ParolesVues, Phrase};
use std::collections::BTreeSet;
use std::path::Path;

/// `None` : pas de montage, ou aucun sous-titre ne s'y voit. Un montage illisible se dit en l'ouvrant, pas ici.
pub(crate) fn phrases_du_montage(racine: &Path, video: &Id) -> Option<Vec<Phrase>> {
    let montage = lire(racine, video).ok().flatten()?;
    let corrigees: BTreeSet<(&Id, &Id)> = montage.sous_titres.medias.iter().flat_map(|m| m.phrases.iter().filter(|p| p.corrigee).map(|p| (&m.media, &p.id))).collect();
    let vues = phrases_vues(&montage).into_iter().map(|v| Phrase { corrigee: corrigees.contains(&(&v.media, &v.id)), id: v.id, debut_s: v.debut_s, fin_s: v.fin_s, mots: v.mots });
    Some(vues.collect::<Vec<_>>()).filter(|v| !v.is_empty())
}

pub(crate) fn voir_les_paroles(regie: &Regie, video: &Id) -> Result<ParolesVues, Erreur> {
    let vues = paroles::voir(regie, video)?;
    let racine = regie.etat()?.atelier(&regie.lieux.donnees)?.racine.clone();
    Ok(ParolesVues { du_montage: phrases_du_montage(&racine, video), ..vues })
}
