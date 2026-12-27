//! La vraie fenêtre, cachée : la page suit le thème choisi. Sans le banc de Rust : une fenêtre ne vit que sur le fil principal.
#![allow(clippy::unwrap_used, clippy::panic)]
use regie_appli::{contexte, theme};
use regie_commandes::{Lieux, Programmes, Regie};
use regie_formats::{Action, Preference, Theme};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, WebviewWindow};

const PATIENCE: Duration = Duration::from_secs(20);

/// La fenêtre naît quand l'appli se met à tourner.
fn principale(appli: &AppHandle) -> WebviewWindow {
    let depart = Instant::now();
    loop {
        if let Some(fenetre) = appli.get_webview_window("main") { return fenetre }
        assert!(depart.elapsed() < PATIENCE, "la fenêtre principale : jamais vue");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Rien tant que la page se charge : la question se perd avec la page d'avant.
fn sombre(fenetre: &WebviewWindow) -> Option<bool> {
    let (dire, entendre) = mpsc::channel();
    fenetre.eval_with_callback("matchMedia('(prefers-color-scheme: dark)').matches", move |vu| dire.send(vu).unwrap_or_default()).unwrap();
    entendre.recv_timeout(Duration::from_secs(1)).ok().map(|vu| vu == "true")
}

fn attendre(fenetre: &WebviewWindow, voulu: bool, quoi: &str) {
    let depart = Instant::now();
    while sombre(fenetre) != Some(voulu) {
        assert!(depart.elapsed() < PATIENCE, "{quoi} : la page ne suit pas");
        std::thread::sleep(Duration::from_millis(20));
    }
    println!("{quoi} : la page suit");
}

fn scenes(fenetre: &WebviewWindow, regie: &Regie) {
    let depart = Instant::now();
    let ordinateur = loop {
        if let Some(vu) = sombre(fenetre) { break vu }
        assert!(depart.elapsed() < PATIENCE, "la page ne répond pas");
        std::thread::sleep(Duration::from_millis(20));
    };
    // Une Régie neuve est sombre, même sur un ordinateur clair.
    theme::suivre(fenetre.app_handle());
    attendre(fenetre, true, "au départ");
    for (choix, voulu) in [(Theme::Clair, false), (Theme::Sombre, true), (Theme::Clair, false), (Theme::CommeLOrdinateur, ordinateur)] {
        regie.agir(Action::ChangerPreference { preference: Preference::Theme(choix) }).unwrap();
        theme::suivre(fenetre.app_handle());
        attendre(fenetre, voulu, &format!("{choix:?}"));
    }
}

fn main() {
    let dossier = tempfile::tempdir().unwrap();
    let lieux = Lieux { donnees: dossier.path().join("donnees"), personnel: dossier.path().join("personnel") };
    let regie = Arc::new(Regie::ouvrir(lieux, Programmes::default(), "0.0.0").unwrap());
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut appli = tauri::Builder::default().build(contexte()).unwrap();
    // Ni icône dans le Dock, ni premier plan pris à ce que fait l'utilisateur.
    #[cfg(target_os = "macos")]
    appli.set_activation_policy(tauri::ActivationPolicy::Prohibited);
    appli.manage(regie.clone());
    let poignee = appli.handle().clone();
    std::thread::spawn(|| {
        std::thread::sleep(3 * PATIENCE);
        eprintln!("la fenêtre ne répond plus");
        std::process::exit(1);
    });
    std::thread::spawn(move || {
        let tient = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scenes(&principale(&poignee), &regie))).is_ok();
        regie.fermer();
        // Le dossier d'essai ne s'efface qu'ici : la sortie n'attend personne.
        dossier.close().unwrap_or_default();
        std::process::exit(i32::from(!tient));
    });
    appli.run(|_, _| {});
}
