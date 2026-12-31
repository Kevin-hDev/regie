//! Fermer la fenêtre sans quitter Régie, si l'utilisateur l'a choisi, et seulement quand il peut la retrouver.
use crate::fermeture::Fermeture;
use crate::sommeil::SansFenetre;
use regie_commandes::Regie;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager, WebviewWindow};

/// Le choix de l'utilisateur, lu d'avance : au moment de fermer, un travail peut tenir Régie, et la croix doit répondre tout de suite.
#[derive(Default)]
pub(crate) struct Presence(AtomicBool);

/// À l'ouverture, puis à chaque préférence changée.
pub(crate) fn suivre(appli: &AppHandle) {
    let (Some(regie), Some(presence)) = (appli.try_state::<Arc<Regie>>(), appli.try_state::<Presence>()) else { return };
    presence.0.store(regie.reste_ouverte(), Ordering::Relaxed);
    #[cfg(windows)]
    crate::icone::revoir(appli);
}

/// Réveillée par une IA, elle garde sa propre façon de s'éteindre.
pub(crate) fn voulue(appli: &AppHandle) -> bool {
    appli.try_state::<Presence>().is_some_and(|p| p.0.load(Ordering::Relaxed)) && !appli.try_state::<SansFenetre>().is_some_and(|s| s.encore())
}

/// Régie peut rester sans fenêtre : l'utilisateur le veut, et il a de quoi la rouvrir. Sur le Mac, c'est l'icône du Dock.
pub(crate) fn reste(appli: &AppHandle) -> bool {
    #[cfg(windows)]
    if !crate::icone::posee(appli) {
        return false;
    }
    voulue(appli)
}

fn fenetre(appli: &AppHandle) -> Option<WebviewWindow> {
    appli.get_webview_window(crate::PRINCIPALE)
}

pub(crate) fn visible(appli: &AppHandle) -> bool {
    fenetre(appli).is_some_and(|f| f.is_visible().unwrap_or(false))
}

/// La fenêtre se cache et Régie continue. Faux : fermer, c'est quitter.
pub(crate) fn garder(appli: &AppHandle) -> bool {
    if !reste(appli) || appli.try_state::<Fermeture>().is_none_or(|f| f.lancee()) {
        return false;
    }
    let Some(fenetre) = fenetre(appli) else { return false };
    crate::connexion::fermer(appli);
    cacher(fenetre)
}

pub(crate) fn cacher(fenetre: WebviewWindow) -> bool {
    #[cfg(target_os = "macos")]
    if fenetre.is_fullscreen().unwrap_or(false) {
        return sortir_du_plein_ecran(fenetre);
    }
    fenetre.hide().map_err(|cause| eprintln!("fenêtre non masquée : {cause}")).is_ok()
}

/// Cachée en plein écran, elle laisserait un espace noir à sa place.
// ponytail: une attente fixe, tao ne dit pas quand macOS a fini son animation ; à remplacer s'il l'annonce un jour.
#[cfg(target_os = "macos")]
fn sortir_du_plein_ecran(fenetre: WebviewWindow) -> bool {
    let cachee = fenetre.set_fullscreen(false).is_ok();
    tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(std::time::Duration::from_secs(1));
        if let Err(cause) = fenetre.hide() {
            eprintln!("fenêtre non masquée : {cause}");
        }
    });
    cachee
}

/// Ouverte sans prendre le premier plan, Régie reprend sa place dans le Dock. Cela seul ne montre aucune fenêtre.
#[cfg(target_os = "macos")]
pub(crate) fn au_dock(appli: &AppHandle) {
    if let Err(cause) = appli.set_activation_policy(tauri::ActivationPolicy::Regular) {
        eprintln!("icône non ramenée : {cause}");
    }
}
