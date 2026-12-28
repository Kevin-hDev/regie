//! Le thème voulu par l'utilisateur, posé sur toute l'appli : la page le suit par prefers-color-scheme (ecrans/theme/clair.css),
//! et le flou de la fenêtre, les messages et les menus du système avec elle.
use regie_commandes::Regie;
use regie_formats::Theme;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

/// À l'ouverture, avant que la fenêtre se montre, puis à chaque préférence changée.
pub fn suivre(appli: &AppHandle) {
    let Some(regie) = appli.try_state::<Arc<Regie>>() else { return };
    appli.set_theme(match regie.theme() {
        Theme::Sombre => Some(tauri::Theme::Dark),
        Theme::Clair => Some(tauri::Theme::Light),
        Theme::CommeLOrdinateur => None,
    });
}
