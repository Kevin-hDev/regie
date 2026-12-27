//! La fenêtre : fait passer les actions, sert les médias, ouvre les dialogues. Rien d'autre.
#[cfg(target_os = "macos")]
mod coffre;
#[cfg(windows)]
#[path = "coffre_windows.rs"]
mod coffre;
mod commandes;
#[doc(hidden)]
pub mod connexion;
#[cfg(target_os = "macos")]
mod corbeille;
#[cfg(windows)]
#[path = "corbeille_windows.rs"]
mod corbeille;
mod demarrage;
mod depot;
mod fermeture;
#[cfg(target_os = "macos")]
mod glisser;
#[cfg(windows)]
#[path = "glisser_windows.rs"]
mod glisser;
mod langue;
mod medias_fenetre;
mod mise_a_jour;
#[cfg(target_os = "macos")]
mod remplacer;
#[cfg(windows)]
#[path = "remplacer_windows.rs"]
mod remplacer;
mod reseau;
mod sommeil;

use fermeture::Fermeture;
use std::ffi::OsString;
use std::path::PathBuf;
use tauri::{Context, Manager, RunEvent, WindowEvent};

/// La seule fenêtre qui montre les écrans de Régie. `tauri.conf.json` et les permissions la nomment aussi.
pub(crate) const PRINCIPALE: &str = "main";

/// Après une mise à jour : le numéro du programme dont il faut attendre la fin.
pub const APRES: &str = "--apres";

/// Une fois l'ancienne Régie fermée.
pub fn relancer(ancienne: Option<OsString>) -> tauri::Result<()> {
    remplacer::attendre(ancienne);
    lancer(false)
}

#[doc(hidden)]
pub fn contexte() -> Context {
    tauri::generate_context!()
}

/// Le dossier que Tauri donnera à Régie, sans la lancer.
pub fn donnees() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join(&contexte().config().identifier))
}

/// `sans_fenetre` : c'est une IA qui la réveille.
pub fn lancer(sans_fenetre: bool) -> tauri::Result<()> {
    regie_langues::parler(langue::de_l_ordinateur());
    let appli = tauri::Builder::default()
        // En premier : une seconde ouverture ne doit rien démarrer d'autre.
        .plugin(tauri_plugin_single_instance::init(|appli, arguments, _| {
            if !arguments.iter().any(|a| a == regie_ia::SANS_FENETRE) {
                demarrage::ramener(appli);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("regie", medias_fenetre::recevoir)
        .invoke_handler(tauri::generate_handler![commandes::agir, commandes::choisir_dossier, commandes::choisir_fichiers, commandes::montrer, commandes::glisser, commandes::ouvrir_lien, commandes::connecter_instagram, commandes::fermer_connexion])
        .setup(move |appli| {
            // Avant tout le reste : ni icône dans le Dock, ni premier plan pris à ce que fait l'utilisateur.
            #[cfg(target_os = "macos")]
            if sans_fenetre {
                appli.set_activation_policy(tauri::ActivationPolicy::Prohibited);
            }
            demarrage::preparer(appli.handle(), sans_fenetre);
            Ok(())
        })
        .on_window_event(|fenetre, evenement| match evenement {
            // La fenêtre de connexion montre des pages d'ailleurs : la fermer ne ferme pas Régie, y lâcher un fichier ne l'autorise pas.
            _ if fenetre.label() != PRINCIPALE => {}
            WindowEvent::CloseRequested { api, .. } => {
                if demarrage::congedier(fenetre.app_handle()) {
                    api.prevent_close();
                }
            }
            WindowEvent::Focused(true) => demarrage::relire(fenetre.app_handle()),
            WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) => depot::recevoir(fenetre.app_handle(), paths.clone()),
            _ => {}
        })
        .build(contexte())?;
    appli.run(|appli, evenement| {
        let Some(fermeture) = appli.try_state::<Fermeture>() else { return };
        match evenement {
            RunEvent::ExitRequested { api, .. } if !fermeture.faite() => {
                api.prevent_exit();
                fermeture.lancer();
            }
            // Une icône cliquée, l'appli ouverte depuis le Finder : macOS ne lance pas de seconde Régie, il prévient la première.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => demarrage::ramener(appli),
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
