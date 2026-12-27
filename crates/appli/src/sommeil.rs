//! Réveillée par une IA, Régie travaille sans fenêtre. Elle se rendort seule, ou devient une Régie ordinaire quand l'utilisateur l'ouvre.
use crate::demarrage::{dire, montrer};
use crate::fermeture::Fermeture;
use regie_commandes::Regie;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Sans une demande pendant ce temps, et sans travail en cours, plus personne n'a besoin d'elle.
const REPOS: Duration = Duration::from_secs(600);
const REGARD: Duration = Duration::from_secs(15);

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
    if let Err(cause) = appli.set_activation_policy(tauri::ActivationPolicy::Regular) {
        eprintln!("icône non ramenée : {cause}");
    }
    if let Err(erreur) = montrer(appli) {
        dire(appli, &erreur.message, || {});
    }
}

pub(crate) fn veiller(appli: &AppHandle, regie: Arc<Regie>) -> io::Result<()> {
    let appli = appli.clone();
    thread::Builder::new().name("sommeil".into()).spawn(move || {
        while regie.sert_une_ia(REPOS) {
            thread::sleep(REGARD);
            if !appli.state::<SansFenetre>().0.load(Ordering::Relaxed) {
                return;
            }
        }
        appli.state::<Fermeture>().lancer();
    })?;
    Ok(())
}
