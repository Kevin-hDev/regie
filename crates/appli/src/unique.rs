//! Une seule Régie à la fois : la seconde ramène la fenêtre de la première, puis s'en va.
use crate::{demarrage, Depart};
use tauri::{Builder, Wry};

/// À poser en premier : une seconde ouverture ne doit rien démarrer d'autre.
pub(crate) fn garder(appli: Builder<Wry>, identifiant: &str) -> Builder<Wry> {
    #[cfg(target_os = "macos")]
    if !place::a_l_utilisateur(&place::du_greffon(identifiant)) {
        eprintln!("Un autre compte occupe le rendez-vous de Régie : elle s'ouvre sans le lire.");
        return appli;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = identifiant;
    appli.plugin(tauri_plugin_single_instance::init(|appli, arguments, _| {
        if arguments.iter().all(|a| Depart::lu(Some(a.as_ref())) == Depart::Utilisateur) {
            demarrage::ramener(appli);
        }
    }))
}

/// Le greffon donne rendez-vous dans `/tmp`, où tout compte du Mac peut poser un fichier avant lui, et Régie se fermerait dès que
/// quelqu'un y répond.
#[cfg(target_os = "macos")]
mod place {
    use std::io::ErrorKind;
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};

    /// Le chemin que `tauri-plugin-single-instance` 2.4.4 écrit en dur (`platform_impl/macos.rs`).
    pub(super) fn du_greffon(identifiant: &str) -> PathBuf {
        PathBuf::from(format!("/tmp/{}_si.sock", identifiant.replace(['.', '-'], "_")))
    }

    pub(super) fn a_l_utilisateur(place: &Path) -> bool {
        match place.symlink_metadata() {
            Ok(infos) => infos.uid() == rustix::process::getuid().as_raw(),
            Err(panne) => panne.kind() == ErrorKind::NotFound,
        }
    }

    #[cfg(test)]
    mod essais {
        use super::*;

        #[test]
        fn seule_une_place_libre_ou_a_l_utilisateur_sert_de_rendez_vous() {
            assert!(a_l_utilisateur(&std::env::temp_dir()));
            assert!(a_l_utilisateur(&std::env::temp_dir().join("regie-personne")));
            assert!(!a_l_utilisateur(Path::new("/private/etc/hosts")), "un fichier de l'administrateur");
            assert!(!a_l_utilisateur(Path::new("/etc")), "un lien posé par un autre compte");
            let dossier = tempfile::tempdir().unwrap();
            let lien = dossier.path().join("lien");
            std::os::unix::fs::symlink("/private/etc/hosts", &lien).unwrap();
            assert!(a_l_utilisateur(&lien), "un lien à soi, où qu'il mène");
        }

        #[test]
        fn le_chemin_suit_la_regle_du_greffon() {
            assert_eq!(du_greffon("io.exemple.une-appli"), Path::new("/tmp/io_exemple_une_appli_si.sock"));
        }
    }
}
