//! Le menu du haut de l'écran. Avec le « Quit » de Tauri, Cmd+Q arrête Régie net, sans rien lui demander : un export y serait perdu.
use crate::demarrage::congedier;
use regie_langues::dit;
use tauri::menu::{Menu, MenuItem, MenuItemKind};
use tauri::AppHandle;

const QUITTER: &str = "quitter";

/// Celui de Tauri, sauf sa dernière ligne. Sans son menu « Edit », copier et coller au clavier ne marchent plus dans la page.
pub fn poser(appli: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::default(appli)?;
    if let Some(MenuItemKind::Submenu(regie)) = menu.items()?.first() {
        regie.remove_at(regie.items()?.len().saturating_sub(1))?;
        regie.append(&MenuItem::with_id(appli, QUITTER, dit!("Quitter Régie"), true, Some("Cmd+Q"))?)?;
    }
    appli.set_menu(menu)?;
    Ok(())
}

pub fn choisir(appli: &AppHandle, choix: &str) {
    // Rien à fermer : Régie n'a pas pu s'ouvrir.
    if choix == QUITTER && !congedier(appli) {
        appli.exit(0);
    }
}
