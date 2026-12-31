//! La vraie fenêtre de connexion, cachée, devant un faux Fewchat de cet ordinateur. Sans le banc de Rust : une fenêtre ne vit que sur le fil principal.
#![allow(clippy::unwrap_used, clippy::panic)]
use regie_appli::connexion::{demander, fermer};
use regie_appli::contexte;
use regie_formats::CodeErreur;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{async_runtime, Manager, Url, WebviewWindow};

const SESSION: &str = "32503680000.a1a1a1a1";
const PATIENCE: Duration = Duration::from_secs(20);
/// Commande Régie, cherche le micro chez elle et dans des cadres à elle, puis dit ce qu'elle a obtenu. Elle n'ouvre pas le micro :
/// l'ordinateur demanderait à l'utilisateur.
const MALVEILLANTE: &str = "<body><script>(async () => {
    const commande = await window.__TAURI_INTERNALS__.invoke('agir', { action: { type: 'automations' } }).then(() => 'obtenu', (e) => 'refus ' + e);
    const micro = (f) => typeof f.navigator.mediaDevices;
    const cadre = (champs) => document.body.appendChild(Object.assign(document.createElement('iframe'), champs));
    const charge = (champs) => new Promise((fini) => { const c = cadre({ ...champs, onload: () => fini(micro(c.contentWindow)) }); });
    const micros = [isSecureContext, micro(window), micro(cadre({}).contentWindow), await charge({ srcdoc: 'x' }), await charge({ src: '/cadre' })];
    await fetch('/rapport?' + encodeURIComponent([commande, 'micro', ...micros].join('_')));
    location = '/auth/callback';
})()</script>";

/// Vrai dès qu'une page d'ailleurs a pu commander Régie.
static COMMANDEE: AtomicBool = AtomicBool::new(false);

#[tauri::command]
fn agir(fenetre: WebviewWindow) {
    if fenetre.label() != "main" {
        COMMANDEE.store(true, Ordering::SeqCst);
    }
}

#[derive(Default)]
struct Faux {
    sans_cookie: AtomicBool,
    attend: AtomicBool,
    rapport: Mutex<Option<String>>,
}

impl Faux {
    fn attendre<T>(&self, quoi: &str, lire: impl Fn(&Self) -> Option<T>) -> T {
        let depart = Instant::now();
        loop {
            if let Some(vu) = lire(self) { return vu }
            assert!(depart.elapsed() < PATIENCE, "{quoi} : jamais vu");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn repondre(&self, mut client: TcpStream) {
        let mut demande = String::new();
        if BufReader::new(&client).read_line(&mut demande).is_err() { return }
        let chemin = demande.split(' ').nth(1).unwrap_or_default().to_owned();
        let page = |corps: &str| format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corps}", corps.len());
        let renvoi = |vers: &str, entete: &str| format!("HTTP/1.1 303 See Other\r\nLocation: {vers}\r\n{entete}Content-Length: 0\r\nConnection: close\r\n\r\n");
        let reponse = match chemin.split('?').next().unwrap_or_default() {
            "/auth/login" => renvoi("/instagram", ""),
            "/instagram" if self.attend.load(Ordering::SeqCst) => {
                *self.rapport.lock().unwrap() = Some("page ouverte".into());
                page("en attente")
            }
            "/instagram" => page(MALVEILLANTE),
            "/rapport" => {
                *self.rapport.lock().unwrap() = chemin.split_once('?').map(|(_, r)| r.to_owned());
                page("")
            }
            "/auth/callback" if self.sans_cookie.load(Ordering::SeqCst) => renvoi("/admin/dashboard", ""),
            "/auth/callback" => renvoi("/admin/dashboard", &format!("Set-Cookie: dms_session={SESSION}; Path=/; HttpOnly; SameSite=Lax; Max-Age=600\r\n")),
            _ => page("tableau de bord"),
        };
        // La fenêtre se ferme souvent avant d'avoir tout lu.
        client.write_all(reponse.as_bytes()).unwrap_or_default();
    }
}

fn scenes(principale: &WebviewWindow, origine: &Url, faux: &Faux) {
    let connecter = || async_runtime::block_on(async_runtime::spawn({
        let (principale, origine) = (principale.clone(), origine.clone());
        async move { demander(&principale, origine, false).await }
    })).unwrap();
    let fermee = || faux.attendre("la fermeture", |_| principale.get_webview_window("fewchat").is_none().then_some(()));

    assert_eq!(connecter().unwrap().as_deref(), Some(SESSION));
    let rapport = faux.rapport.lock().unwrap().take().unwrap();
    assert!(rapport.starts_with("refus") && rapport.contains("not%20allowed") && !COMMANDEE.load(Ordering::SeqCst), "{rapport}");
    fermee();
    // Vrai d'abord : ailleurs que sur une page sûre, le navigateur n'a pas de micro à donner, et l'essai ne dirait rien.
    assert!(rapport.ends_with("_micro_true_undefined_undefined_undefined_undefined"), "{rapport}");
    println!("connecté, et la page n'a rien pu commander ni écouter : {rapport}");

    // Privée : la connexion précédente ne sert pas à la suivante.
    faux.sans_cookie.store(true, Ordering::SeqCst);
    assert!(connecter().unwrap_err().message.contains("mot de passe"));
    fermee();
    println!("sans connexion déposée : dit, et rien n'est resté de la fenêtre d'avant");

    faux.attend.store(true, Ordering::SeqCst);
    faux.rapport.lock().unwrap().take();
    std::thread::scope(|fils| {
        let premiere = fils.spawn(connecter);
        faux.attendre("la page", |f| f.rapport.lock().unwrap().take());
        assert_eq!(connecter().unwrap_err().code, CodeErreur::Occupe);
        fermer(principale.app_handle());
        assert_eq!(premiere.join().unwrap().unwrap(), None);
    });
    fermee();
    println!("fermée par l'utilisateur : renoncé, sans erreur");
}

fn main() {
    let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
    let origine = Url::parse(&format!("http://localhost:{}", ecoute.local_addr().unwrap().port())).unwrap();
    let faux = Arc::new(Faux::default());
    let serveur = faux.clone();
    std::thread::spawn(move || for client in ecoute.incoming().flatten() {
        let serveur = serveur.clone();
        std::thread::spawn(move || serveur.repondre(client));
    });
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut appli = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![agir])
        .setup(|appli| Ok(regie_appli::fenetre::creer(appli.handle())?))
        .build(contexte()).unwrap();
    // Ni icône dans le Dock, ni premier plan pris à ce que fait l'utilisateur.
    #[cfg(target_os = "macos")]
    appli.set_activation_policy(tauri::ActivationPolicy::Prohibited);
    let poignee = appli.handle().clone();
    std::thread::spawn(|| {
        std::thread::sleep(3 * PATIENCE);
        eprintln!("la fenêtre de connexion ne répond plus");
        std::process::exit(1);
    });
    std::thread::spawn(move || {
        let tient = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let principale = faux.attendre("la fenêtre principale", |_| poignee.get_webview_window("main"));
            scenes(&principale, &origine, &faux);
        })).is_ok();
        std::process::exit(i32::from(!tient));
    });
    appli.run(|_, _| {});
}
