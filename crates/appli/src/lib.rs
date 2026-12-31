//! La fenêtre : fait passer les actions, sert les médias, ouvre les dialogues. Rien d'autre.
#[cfg(target_os = "macos")]
mod au_demarrage;
#[cfg(windows)]
#[path = "au_demarrage_windows.rs"]
mod au_demarrage;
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
/// Public pour l'essai de la vraie fenêtre (tests/export.rs), comme `menu_mac` et `quitter`.
#[doc(hidden)]
pub mod demarrage;
mod depot;
/// Public pour les essais de la vraie fenêtre (tests/cachee).
pub mod fenetre;
mod fermeture;
#[cfg(target_os = "macos")]
mod glisser;
#[cfg(windows)]
#[path = "glisser_windows.rs"]
mod glisser;
#[cfg(windows)]
#[path = "icone_windows.rs"]
mod icone;
mod langue;
#[doc(hidden)]
pub mod medias_fenetre;
#[cfg(target_os = "macos")]
#[doc(hidden)]
pub mod menu_mac;
mod mise_a_jour;
mod navigateur;
#[cfg(target_os = "macos")]
mod notifications;
#[cfg(windows)]
#[path = "notifications_windows.rs"]
mod notifications;
mod ordinateur;
mod presence;
#[doc(hidden)]
pub mod quitter;
#[cfg(target_os = "macos")]
mod remplacer;
#[cfg(windows)]
#[path = "remplacer_windows.rs"]
mod remplacer;
mod reseau;
mod sommeil;
/// Public pour l'essai de la vraie fenêtre (tests/theme.rs).
pub mod theme;
mod unique;
mod veilleur;
mod xml;

use fermeture::Fermeture;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use tauri::{Context, Manager, RunEvent, WindowEvent};

/// La seule fenêtre qui montre les écrans de Régie. `tauri.conf.json` et les permissions la nomment aussi.
pub(crate) const PRINCIPALE: &str = "main";

/// Après une mise à jour : le numéro du programme dont il faut attendre la fin.
pub const APRES: &str = "--apres";

/// Ce que l'ordinateur ajoute quand il ouvre Régie avec lui.
pub(crate) const AU_DEMARRAGE: &str = "--au-demarrage";

/// Qui ouvre Régie. Seul l'utilisateur lui fait prendre le premier plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depart {
    Utilisateur,
    /// Une IA la réveille : ni fenêtre, ni icône.
    Ia,
    /// L'ordinateur s'allume, ou une mise à jour s'est faite fenêtre fermée.
    Ordinateur,
}

impl Depart {
    pub fn lu(option: Option<&OsStr>) -> Self {
        match option {
            Some(option) if option == regie_ia::SANS_FENETRE => Self::Ia,
            Some(option) if option == AU_DEMARRAGE => Self::Ordinateur,
            _ => Self::Utilisateur,
        }
    }
}

/// Une fois l'ancienne Régie fermée.
pub fn relancer(ancienne: Option<OsString>, depart: Depart) -> tauri::Result<()> {
    remplacer::attendre(ancienne);
    lancer(depart)
}

#[doc(hidden)]
pub fn contexte() -> Context {
    tauri::generate_context!()
}

/// Le dossier que Tauri donnera à Régie, sans la lancer.
pub fn donnees() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join(&contexte().config().identifier))
}

/// Ce que les écrans peuvent appeler. Public pour l'essai de la vraie fenêtre (tests/cachee).
#[doc(hidden)]
pub fn gestes() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![commandes::agir, commandes::choisir_dossier, commandes::choisir_fichiers, commandes::montrer, commandes::glisser, commandes::ouvrir_lien, commandes::connecter_instagram, commandes::fermer_connexion]
}

pub fn lancer(depart: Depart) -> tauri::Result<()> {
    regie_langues::parler(langue::de_l_ordinateur());
    let contexte = contexte();
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut appli = unique::garder(tauri::Builder::default(), &contexte.config().identifier)
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("regie", medias_fenetre::recevoir)
        .invoke_handler(gestes())
        .setup(move |appli| {
            // D'abord elle : `preparer` la suppose née.
            fenetre::creer(appli.handle())?;
            demarrage::preparer(appli.handle(), depart);
            // Après elle : le menu parle la langue que Régie vient de lire.
            #[cfg(target_os = "macos")]
            menu_mac::poser(appli.handle())?;
            Ok(())
        })
        .on_menu_event(|_appli, _choix| {
            #[cfg(target_os = "macos")]
            menu_mac::choisir(_appli, _choix.id.as_ref());
        })
        .on_window_event(|fenetre, evenement| match evenement {
            // La fenêtre de connexion montre des pages d'ailleurs : la fermer ne ferme pas Régie, y lâcher un fichier ne l'autorise pas.
            _ if fenetre.label() != PRINCIPALE => {}
            WindowEvent::CloseRequested { api, .. } => {
                if presence::garder(fenetre.app_handle()) || demarrage::congedier(fenetre.app_handle()) {
                    api.prevent_close();
                }
            }
            WindowEvent::Focused(true) => demarrage::relire(fenetre.app_handle()),
            WindowEvent::Focused(false) => veilleur::tout_vu(fenetre.app_handle()),
            WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) => depot::recevoir(fenetre.app_handle(), paths.clone()),
            _ => {}
        })
        .build(contexte)?;
    // Ni icône dans le Dock, ni premier plan pris à ce que fait l'utilisateur. Dès maintenant : `setup` ne passe qu'une fois Régie devant.
    #[cfg(target_os = "macos")]
    if depart != Depart::Utilisateur {
        appli.set_activation_policy(tauri::ActivationPolicy::Prohibited);
    }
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
            // macOS quitte par le Dock ou en s'éteignant sans passer par la demande ci-dessus : dernier endroit où attendre.
            RunEvent::Exit => {
                fermeture.lancer();
                fermeture.attendre();
            }
            _ => {}
        }
    });
    Ok(())
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn seul_l_utilisateur_fait_passer_regie_devant() {
        let lu = |option: &str| Depart::lu(Some(option.as_ref()));
        assert_eq!([lu("--sans-fenetre"), lu("--au-demarrage"), lu("/une/video.mp4")], [Depart::Ia, Depart::Ordinateur, Depart::Utilisateur]);
        assert_eq!(Depart::lu(None), Depart::Utilisateur);
    }
}
