//! La fenêtre où l'utilisateur ouvre son Fewchat avec Instagram. Elle n'a aucun droit sur Régie, qui n'y lit que la connexion déposée par Fewchat.
use regie_langues::dit;
use regie_commandes::COOKIE_FEWCHAT;
use regie_formats::{CodeErreur, Erreur};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::async_runtime::channel;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const FENETRE: &str = "fewchat";
const TAILLE: (f64, f64) = (520.0, 760.0);
/// Le Mac donne à toutes les fenêtres de Régie le micro qu'il lui a accordé pour les prises de voix, et wry répond oui sans demander.
const SANS_MICRO: &str = "delete Navigator.prototype.mediaDevices;";

fn pas_ouverte() -> &'static str {
    dit!("La fenêtre de connexion n'a pas pu s'ouvrir. Connecte-toi avec le mot de passe.")
}

/// Change à chaque fois que l'utilisateur renonce : une demande partie avant n'ouvre plus rien et ne range rien.
static TOUR: AtomicU64 = AtomicU64::new(0);

enum Suite {
    Connecte(String),
    SansConnexion,
    Fermee,
}

fn refus(code: CodeErreur, message: &str) -> Erreur {
    Erreur::new(code, message)
}

/// La même sorte d'adresse que Fewchat : les pages de Régie, ses médias et le disque restent hors d'atteinte.
fn permise(origine: &Url, adresse: &Url) -> bool {
    adresse.scheme() == origine.scheme() || adresse.scheme() == "about"
}

/// Fewchat n'ouvre ces pages qu'une fois la connexion faite.
fn arrivee(origine: &Url, adresse: &Url) -> bool {
    adresse.origin() == origine.origin() && adresse.path().starts_with("/admin/")
}

/// Sans barre d'adresse, le titre est le seul endroit où l'utilisateur voit à quel site il parle.
fn titre(adresse: &Url) -> String {
    dit!("Connexion à Fewchat · {}", adresse.host_str().unwrap_or_default())
}

fn lire(fenetre: &WebviewWindow, origine: &Url) -> Option<String> {
    let deposes = fenetre.cookies_for_url(origine.clone()).inspect_err(|cause| eprintln!("connexion à Fewchat illisible : {cause}")).ok()?;
    deposes.into_iter().find(|un| un.name() == COOKIE_FEWCHAT).map(|un| un.value().to_owned())
}

/// `None` : l'utilisateur a fermé la fenêtre. `montree` : les essais la laissent cachée.
pub async fn demander(principale: &WebviewWindow, origine: Url, montree: bool) -> Result<Option<String>, Erreur> {
    if let Some(ouverte) = principale.get_webview_window(FENETRE) {
        ouverte.set_focus().unwrap_or_else(|cause| eprintln!("fenêtre de connexion restée derrière : {cause}"));
        return Err(refus(CodeErreur::Occupe, dit!("La fenêtre de connexion est déjà ouverte. Termine dedans, ou ferme-la.")));
    }
    let pas_ouverte = |cause: String| {
        eprintln!("fenêtre de connexion non ouverte : {cause}");
        refus(CodeErreur::Interne, pas_ouverte())
    };
    let depart = origine.join("/auth/login").map_err(|cause| pas_ouverte(cause.to_string()))?;
    // La première nouvelle décide ; les suivantes n'ont plus de place et se perdent.
    let (dire, mut suite) = channel(1);
    let (site, arrive, quitte) = (origine.clone(), dire.clone(), dire);
    let fenetre = WebviewWindowBuilder::new(principale, FENETRE, WebviewUrl::External(depart))
        .title(titre(&origine))
        .inner_size(TAILLE.0, TAILLE.1)
        .center()
        .visible(montree)
        // Rien d'Instagram ne reste dans Régie une fois la fenêtre fermée.
        .incognito(true)
        .on_download(|_, _| false)
        .initialization_script_for_all_frames(SANS_MICRO)
        .on_navigation(move |adresse| permise(&site, adresse))
        .on_page_load(move |fenetre, page| {
            fenetre.set_title(&titre(page.url())).unwrap_or_else(|cause| eprintln!("titre non changé : {cause}"));
            if !arrivee(&origine, page.url()) {
                return;
            }
            let (origine, arrive, finie) = (origine.clone(), arrive.clone(), page.event() == PageLoadEvent::Finished);
            // Sous Windows, lire les cookies depuis cet appel bloquerait la fenêtre.
            std::thread::spawn(move || match lire(&fenetre, &origine) {
                Some(session) => _ = arrive.try_send(Suite::Connecte(session)),
                None if finie => _ = arrive.try_send(Suite::SansConnexion),
                None => {}
            });
        })
        .parent(principale)
        .and_then(WebviewWindowBuilder::build)
        .map_err(|cause| pas_ouverte(cause.to_string()))?;
    fenetre.on_window_event(move |evenement| {
        if matches!(evenement, WindowEvent::Destroyed) {
            _ = quitte.try_send(Suite::Fermee);
        }
    });
    let suite = suite.recv().await;
    fermer(principale.app_handle());
    match suite {
        Some(Suite::Connecte(session)) => Ok(Some(session)),
        Some(Suite::SansConnexion) => Err(refus(CodeErreur::DemandeInvalide, dit!("Ton Fewchat s'est ouvert, mais Régie n'a pas pu reprendre la connexion. Connecte-toi avec le mot de passe."))),
        Some(Suite::Fermee) | None => Ok(None),
    }
}

pub(crate) fn tour() -> u64 {
    TOUR.load(Ordering::Relaxed)
}

pub(crate) fn renoncer(appli: &AppHandle) {
    TOUR.fetch_add(1, Ordering::Relaxed);
    fermer(appli);
}

pub fn fermer(appli: &AppHandle) {
    if let Some(Err(cause)) = appli.get_webview_window(FENETRE).map(|ouverte| ouverte.destroy()) {
        eprintln!("fenêtre de connexion restée ouverte : {cause}");
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_fenetre_ne_sort_pas_du_web_et_ne_se_croit_arrivee_que_chez_fewchat() {
        let url = |adresse: &str| Url::parse(adresse).unwrap();
        let origine = url("https://mon-fewchat.exemple.test");
        for (adresse, attendu) in [("https://www.instagram.com/oauth", true), ("about:blank", true), ("http://exemple.test", false), ("tauri://localhost", false), ("regie://localhost/a", false), ("file:///etc/hosts", false)] {
            assert_eq!(permise(&origine, &url(adresse)), attendu, "{adresse}");
        }
        for (adresse, attendu) in [("https://mon-fewchat.exemple.test/admin/dashboard", true), ("https://mon-fewchat.exemple.test/login", false), ("https://ailleurs.test/admin/dashboard", false), ("https://mon-fewchat.exemple.test:8443/admin/dashboard", false)] {
            assert_eq!(arrivee(&origine, &url(adresse)), attendu, "{adresse}");
        }
    }
}
