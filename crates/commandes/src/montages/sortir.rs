//! Sortir une vidéo de « Montages » sans perdre son montage : seule la page l'oublie, et « Monter » l'y remet.
use super::sans_montage;
use crate::atelier::Atelier;
use crate::historique::Changement;
use crate::videos::{changer, fait};
use regie_formats::{Erreur, Fait, Fiche, Id};
use regie_langues::dit;
use std::collections::BTreeSet;

/// `trace` : l'empreinte de son montage. Retouché depuis le retrait, il a ramené la vidéo dans la page.
pub(crate) fn est_sortie(fiche: &Fiche, trace: Option<&str>) -> bool {
    trace.is_some() && fiche.hors_montages.as_deref() == trace
}

pub(crate) fn sortir(atelier: &mut Atelier, videos: Vec<Id>) -> Result<Fait, Erreur> {
    let mut changements = Vec::new();
    for id in videos.into_iter().collect::<BTreeSet<_>>() {
        let mut fiche = atelier.video(&id)?.clone();
        let trace = atelier.montages.get(&id).ok_or_else(sans_montage)?.trace().to_owned();
        if !est_sortie(&fiche, Some(&trace)) {
            fiche.hors_montages = Some(trace);
            changements.push(Changement::Fiche(id, Some(Box::new(fiche))));
        }
    }
    let seule = if let [Changement::Fiche(id, _)] = &changements[..] { Some(id.clone()) } else { None };
    let quoi = if seule.is_some() { dit!("Vidéo retirée de Montages").into() } else { dit!("{} vidéos retirées de Montages", changements.len()) };
    fait(atelier, quoi, seule, changements)
}

pub(super) fn remettre(atelier: &mut Atelier, video: &Id) -> Result<Fait, Erreur> {
    changer(atelier, video, dit!("Vidéo remise dans Montages"), |fiche| {
        fiche.hors_montages = None;
        Ok(())
    })
}
