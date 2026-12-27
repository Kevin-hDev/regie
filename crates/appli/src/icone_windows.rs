//! L'icône près de l'heure. Sous Windows, c'est par elle seule qu'on retrouve ou qu'on quitte une Régie dont la fenêtre est fermée.
use crate::demarrage::{congedier, ramener};
use crate::presence::{visible, voulue};
use regie_langues::dit;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

const ICONE: &str = "regie";
const OUVRIR: &str = "ouvrir";
const QUITTER: &str = "quitter";

pub(crate) fn posee(appli: &AppHandle) -> bool {
    appli.tray_by_id(ICONE).is_some()
}

/// Elle suit la préférence. Fenêtre cachée, elle attend que l'utilisateur l'ait rouverte pour partir.
pub(crate) fn revoir(appli: &AppHandle) {
    let ici = appli.clone();
    let demande = appli.run_on_main_thread(move || match (voulue(&ici), posee(&ici)) {
        (true, false) => {
            if let Err(cause) = poser(&ici) {
                eprintln!("icône non posée, fermer la fenêtre quittera donc Régie : {cause}");
            }
        }
        (false, true) if visible(&ici) => drop(ici.remove_tray_by_id(ICONE)),
        _ => {}
    });
    if let Err(cause) = demande {
        eprintln!("icône non revue : {cause}");
    }
}

fn poser(appli: &AppHandle) -> tauri::Result<()> {
    let ouvrir = MenuItem::with_id(appli, OUVRIR, dit!("Ouvrir Régie"), true, None::<&str>)?;
    let quitter = MenuItem::with_id(appli, QUITTER, dit!("Quitter Régie"), true, None::<&str>)?;
    // Sans image, elle serait là sans se voir.
    let image = appli.default_window_icon().cloned().ok_or(tauri::Error::AssetNotFound("icône".into()))?;
    TrayIconBuilder::with_id(ICONE)
        .icon(image)
        .tooltip("Régie")
        .menu(&Menu::with_items(appli, &[&ouvrir, &quitter])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|appli, choix| match choix.id.as_ref() {
            OUVRIR => ramener(appli),
            QUITTER => {
                congedier(appli);
            }
            _ => {}
        })
        .on_tray_icon_event(|icone, evenement| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = evenement {
                ramener(icone.app_handle());
            }
        })
        .build(appli)
        .map(|_| ())
}
