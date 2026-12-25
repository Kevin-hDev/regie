//! La fenêtre : fait passer les actions, sert les médias, ouvre les dialogues. Rien d'autre.
mod commandes;
#[cfg(target_os = "macos")]
mod corbeille;
#[cfg(not(target_os = "macos"))]
#[path = "corbeille_ailleurs.rs"]
mod corbeille;
mod demarrage;
mod depot;
mod fermeture;
#[cfg(target_os = "macos")]
mod glisser;
#[cfg(not(target_os = "macos"))]
#[path = "glisser_ailleurs.rs"]
mod glisser;
mod medias_fenetre;
mod reseau;

use fermeture::Fermeture;
use tauri::{Manager, RunEvent, WindowEvent};

pub fn lancer() -> tauri::Result<()> {
    let appli = tauri::Builder::default()
        // En premier : une seconde ouverture ne doit rien démarrer d'autre.
        .plugin(tauri_plugin_single_instance::init(|appli, _, _| demarrage::ramener(appli)))
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("regie", medias_fenetre::recevoir)
        .invoke_handler(tauri::generate_handler![commandes::agir, commandes::choisir_dossier, commandes::choisir_fichiers, commandes::montrer, commandes::glisser, commandes::ouvrir_lien])
        .setup(|appli| {
            demarrage::preparer(appli.handle());
            Ok(())
        })
        .on_window_event(|fenetre, evenement| match evenement {
            WindowEvent::CloseRequested { api, .. } => {
                if let Some(fermeture) = fenetre.try_state::<Fermeture>().filter(|f| !f.faite()) {
                    api.prevent_close();
                    if let Err(cause) = fenetre.hide() {
                        eprintln!("fenêtre non masquée : {cause}");
                    }
                    fermeture.lancer();
                }
            }
            WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) => depot::recevoir(fenetre.app_handle(), paths.clone()),
            _ => {}
        })
        .build(tauri::generate_context!())?;
    appli.run(|appli, evenement| {
        let Some(fermeture) = appli.try_state::<Fermeture>() else { return };
        match evenement {
            RunEvent::ExitRequested { api, .. } if !fermeture.faite() => {
                api.prevent_exit();
                fermeture.lancer();
            }
            // macOS quitte par Cmd+Q sans passer par la demande ci-dessus : dernier endroit où attendre.
            RunEvent::Exit => {
                fermeture.lancer();
                fermeture.attendre();
            }
            _ => {}
        }
    });
    Ok(())
}
