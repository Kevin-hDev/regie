//! Ouvrir une adresse dans le navigateur de l'utilisateur.
use tauri::AppHandle;

/// Demandé au système lui-même : la commande `open` montrerait l'adresse à tous les comptes du Mac (`ps`), et celle qui connecte
/// Metricool porte de quoi répondre à la place de l'utilisateur.
#[cfg(target_os = "macos")]
pub(crate) fn ouvrir(appli: &AppHandle, adresse: &str) -> bool {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSString, NSURL};
    use std::time::Duration;
    let (dire, entendre) = std::sync::mpsc::channel();
    let adresse = adresse.to_owned();
    let demande = appli.run_on_main_thread(move || {
        let ouverte = NSURL::URLWithString(&NSString::from_str(&adresse)).is_some_and(|url| NSWorkspace::sharedWorkspace().openURL(&url));
        // Personne n'écoute plus : l'attente ci-dessous a déjà répondu.
        dire.send(ouverte).ok();
    });
    demande.is_ok() && entendre.recv_timeout(Duration::from_secs(10)).unwrap_or(false)
}

#[cfg(windows)]
pub(crate) fn ouvrir(_: &AppHandle, adresse: &str) -> bool {
    tauri_plugin_opener::open_url(adresse, None::<&str>).is_ok()
}
