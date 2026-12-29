//! Quitter Régie pendant un export : la fenêtre disparaît, l'export finit, puis Régie se ferme.
use crate::fermeture::Fermeture;
use regie_commandes::Regie;
use regie_formats::{EtatTravail, Evenement, GenreTravail};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

/// L'utilisateur a quitté ; la fin de l'export fermera Régie.
#[derive(Default)]
pub(crate) struct ApresExport(AtomicBool);

/// Vrai : un export finit d'abord.
pub(crate) fn attendre_l_export(appli: &AppHandle) -> bool {
    let (Some(regie), Some(demande)) = (appli.try_state::<Arc<Regie>>(), appli.try_state::<ApresExport>()) else { return false };
    // Notée avant de regarder : un export qui finit entre les deux ferme Régie lui-même.
    demande.0.store(true, Ordering::SeqCst);
    regie.exporte()
}

/// L'utilisateur est revenu.
pub fn oublier(appli: &AppHandle) {
    if let Some(demande) = appli.try_state::<ApresExport>() {
        demande.0.store(false, Ordering::SeqCst);
    }
}

/// À chaque annonce. Fini, raté ou arrêté : plus rien ne retient Régie.
pub(crate) fn suivre(appli: &AppHandle, evenement: &Evenement) {
    let Evenement::Travail { travail } = evenement else { return };
    let fini = travail.genre == GenreTravail::Export && !matches!(travail.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. });
    if fini && appli.state::<ApresExport>().0.swap(false, Ordering::SeqCst) {
        appli.state::<Fermeture>().lancer();
    }
}
