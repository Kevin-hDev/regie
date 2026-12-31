//! Un fil (Worker) naît d'un fichier de code : la règle de contenu doit venir avec lui.
#![allow(clippy::unwrap_used, clippy::panic)]
mod cachee;

use cachee::{attendre, demander, jouer};
use regie_appli::contexte;

/// La réponse arrive après coup : la page la garde, l'essai la relit.
const DEMANDE: &str = r#"(() => {
    if (globalThis.regles) return globalThis.regles;
    const adresses = ['script[src]', 'link[rel=stylesheet]'].map((quoi) => document.querySelector(quoi)).map((un) => un?.src ?? un?.href);
    if (!globalThis.demande && adresses.every(Boolean)) {
        globalThis.demande = Promise.all(adresses.map((une) => fetch(une).then((lue) => lue.headers.get('content-security-policy') ?? 'aucune')))
            .then((lues) => { globalThis.regles = lues; });
    }
    return null;
})()"#;

/// ⌘A, ⌘C, ⌘X et ⌘V sont aussi dans le menu « Edit » : la page doit les recevoir avant lui, et rien ne doit être copié de ceux qu'elle garde.
#[cfg(target_os = "macos")]
fn les_touches_du_menu_vont_d_abord_a_la_page(fenetre: &tauri::WebviewWindow) {
    use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSView};
    use objc2_foundation::{MainThreadMarker, NSPoint, NSString};

    fn page(vue: &NSView) -> Option<objc2::rc::Retained<NSView>> {
        vue.subviews().iter().find_map(|une| if une.class().name().to_string_lossy().contains("WebView") { Some(une) } else { page(&une) })
    }
    demander(fenetre, r#"(() => {
        globalThis.recues = [];
        addEventListener('keydown', (frappe) => { frappe.preventDefault(); recues.push(`${frappe.metaKey ? '⌘' : ''}${frappe.code}`); }, true);
        for (const menu of ['copy', 'cut', 'paste', 'selectstart']) addEventListener(menu, () => recues.push(menu), true);
    })()"#);
    fenetre.run_on_main_thread(|| {
        let voulue = NSApplication::sharedApplication(MainThreadMarker::new().unwrap()).windows().iter().find_map(|une| Some((page(&*une.contentView()?)?, une.clone())));
        let (vue, une) = voulue.unwrap();
        assert!(une.makeFirstResponder(Some(&vue)));
        for (lettre, code) in [("a", 0), ("c", 8), ("x", 7), ("v", 9)] {
            let lettre = NSString::from_str(lettre);
            let frappe = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                NSEventType::KeyDown, NSPoint::new(0.0, 0.0), NSEventModifierFlags::Command, 0.0, une.windowNumber(), None, &lettre, &lettre, false, code,
            ).unwrap();
            assert!(une.performKeyEquivalent(&frappe), "la page ne prend pas ⌘{lettre}");
        }
    }).unwrap();
    let recues = attendre("les quatre touches", || demander(fenetre, "globalThis.recues.length < 4 ? null : globalThis.recues.join(' ')").filter(|lu| lu != "null"));
    assert_eq!(recues, r#""⌘KeyA ⌘KeyC ⌘KeyX ⌘KeyV""#);
    println!("⌘A, ⌘C, ⌘X et ⌘V arrivent à la page avant le menu du Mac");
}

fn main() {
    let voulue = contexte().config().app.security.csp.as_ref().unwrap().to_string();
    jouer(|_| {}, move |fenetre| {
        let regles: Vec<String> = attendre("la règle des fichiers (écrans construits par « npm run build » ?)", || serde_json::from_str(&demander(fenetre, DEMANDE)?).ok()?);
        assert_eq!(regles, [voulue, "aucune".into()]);
        println!("un fichier de code porte la règle de la page, une feuille de style non");
        #[cfg(target_os = "macos")]
        les_touches_du_menu_vont_d_abord_a_la_page(fenetre);
    });
}
