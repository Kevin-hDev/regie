//! Réveillée par une IA, Régie travaille sans fenêtre. Elle se rendort seule (`veilleur.rs`), ou devient une Régie ordinaire quand l'utilisateur l'ouvre.
use crate::demarrage::{dire, montrer};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager};

pub(crate) struct SansFenetre(AtomicBool);

impl SansFenetre {
    pub(crate) fn new(oui: bool) -> Self {
        Self(AtomicBool::new(oui))
    }

    pub(crate) fn encore(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// L'utilisateur ouvre Régie : la fenêtre se montre, et le restera jusqu'à ce qu'il la ferme.
pub(crate) fn finir(appli: &AppHandle) {
    if !appli.try_state::<SansFenetre>().is_some_and(|etat| etat.0.swap(false, Ordering::Relaxed)) {
        return;
    }
    #[cfg(target_os = "macos")]
    crate::presence::au_dock(appli);
    if let Err(erreur) = montrer(appli) {
        dire(appli, &erreur.message, || {});
    }
}
