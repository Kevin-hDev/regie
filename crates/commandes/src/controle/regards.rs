//! Ce que seul l'utilisateur peut juger : les zones couvertes par les boutons des réseaux, ses retours, et les erreurs à regarder.
use super::destination::Cible;
use super::faits::Faits;
use super::Trouve;
use regie_formats::{Constat, EtatRetour, Fiche, Retour};

/// Vide : aucun des réseaux choisis ne couvre cette vidéo.
pub(super) fn zones(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<Trouve> {
    let verticale = faits.vu.mesures.as_ref().is_some_and(|m| m.hauteur > m.largeur);
    let couvrent = cible.reseaux.iter().filter(|(reseau, _)| verticale && !reseau.connu().zones.is_empty());
    couvrent.map(|(reseau, _)| (Some(*reseau), Constat::ARegarder)).collect()
}

pub(super) fn ouverts(fiche: &Fiche) -> impl Iterator<Item = &Retour> {
    fiche.retours.iter().filter(|r| r.etat == EtatRetour::Ouvert)
}

pub(super) fn retours(faits: &Faits<'_>) -> Vec<Trouve> {
    let nombre = ouverts(faits.fiche).count() as u32;
    if nombre == 0 { Vec::new() } else { vec![(None, Constat::RetoursOuverts { nombre })] }
}
