//! La vraie fenêtre, cachée. Sans le banc de Rust : une fenêtre ne vit que sur le fil principal, l'essai se joue donc à côté.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tauri::{App, AppHandle, Manager, RunEvent, WebviewWindow};

/// Large : un export d'essai dure 8 s sur un Mac libre, bien plus sur une machine chargée.
pub const PATIENCE: Duration = Duration::from_secs(180);

/// Levé, la page peut agir, comme dans l'appli ; sinon elle ne trouve pas Régie.
pub static BRANCHEE: AtomicBool = AtomicBool::new(false);

pub fn attendre<T>(quoi: &str, lire: impl Fn() -> Option<T>) -> T {
    let depart = Instant::now();
    loop {
        if let Some(vu) = lire() { return vu }
        assert!(depart.elapsed() < PATIENCE, "{quoi} : jamais vu");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Rien tant que la page se charge : la question se perd avec la page d'avant.
pub fn demander(fenetre: &WebviewWindow, question: &str) -> Option<String> {
    let (dire, entendre) = mpsc::channel();
    fenetre.eval_with_callback(question, move |vu| dire.send(vu).unwrap_or_default()).unwrap();
    entendre.recv_timeout(Duration::from_secs(1)).ok()
}

/// Comme Régie : la fenêtre naît dans `setup`, et la page écrit au schéma `regie`. L'essai finit le programme.
pub fn jouer(preparer: impl FnOnce(&App), scenes: impl FnOnce(&WebviewWindow) + Send + 'static) {
    let creer = |appli: &mut App| Ok(regie_appli::fenetre::creer(appli.handle())?);
    let gestes = regie_appli::gestes();
    let batie = tauri::Builder::default().invoke_handler(move |demande| BRANCHEE.load(Ordering::Acquire) && gestes(demande)).register_asynchronous_uri_scheme_protocol("regie", regie_appli::medias_fenetre::recevoir);
    #[cfg(target_os = "macos")]
    let batie = batie.on_menu_event(|appli, choix| regie_appli::menu_mac::choisir(appli, choix.id.as_ref()));
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut appli = batie.setup(creer).build(regie_appli::contexte()).unwrap();
    // Ni icône dans le Dock, ni premier plan pris à ce que fait l'utilisateur.
    #[cfg(target_os = "macos")]
    appli.set_activation_policy(tauri::ActivationPolicy::Prohibited);
    preparer(&appli);
    let poignee: AppHandle = appli.handle().clone();
    std::thread::spawn(|| {
        std::thread::sleep(5 * PATIENCE);
        eprintln!("la fenêtre ne répond plus");
        std::process::exit(1);
    });
    std::thread::spawn(move || {
        let joue = || scenes(&attendre("la fenêtre principale", || poignee.get_webview_window("main")));
        std::process::exit(i32::from(std::panic::catch_unwind(std::panic::AssertUnwindSafe(joue)).is_err()));
    });
    // Une Régie qui sort d'elle-même n'a pas tout joué : sans ceci, Cmd+Q rendrait l'essai vert.
    appli.run(|_, evenement| if let RunEvent::Exit = evenement { std::process::exit(1) });
}
