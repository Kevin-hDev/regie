//! Glisser de vrais fichiers hors de la fenêtre, avec le mécanisme du Mac. Le seul endroit en `unsafe`.
use regie_langues::dit;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{define_class, msg_send, AllocAnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource, NSDragOperation, NSEvent, NSEventModifierFlags, NSEventType, NSView, NSWorkspace};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL};
use regie_formats::{CodeErreur, Erreur};
use std::cell::OnceCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;
use tauri::WebviewWindow;

/// Un seul glisser à la fois : macOS refuse le second, et ce refus faisait tomber toute la fenêtre.
static EN_COURS: AtomicBool = AtomicBool::new(false);

define_class!(
    // SAFETY: NSObject n'impose rien à ses sous-classes, et la classe ne porte aucune donnée.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RegieSource"]
    struct Source;
    // SAFETY: le protocole d'objet est fourni par NSObject.
    unsafe impl NSObjectProtocol for Source {}
    // SAFETY: les deux méthodes ont la signature du protocole de macOS.
    unsafe impl NSDraggingSource for Source {
        // SAFETY: sélecteur et types du protocole.
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn permis(&self, _s: &NSDraggingSession, _c: NSDraggingContext) -> NSDragOperation {
            NSDragOperation::Copy
        }
        // SAFETY: sélecteur et types du protocole.
        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        fn fini(&self, _s: &NSDraggingSession, _p: NSPoint, _o: NSDragOperation) {
            EN_COURS.store(false, Ordering::SeqCst);
        }
    }
);

thread_local! { static SOURCE: OnceCell<Retained<Source>> = const { OnceCell::new() }; }

fn refus() -> Erreur {
    Erreur::new(CodeErreur::Interne, dit!("Le glisser n'a pas démarré. Montre le fichier dans son dossier, puis glisse-le de là."))
}

pub(crate) fn commencer(fenetre: &WebviewWindow, fichiers: Vec<PathBuf>) -> Result<(), Erreur> {
    let (envoi, retour) = channel();
    let cible = fenetre.clone();
    fenetre
        .run_on_main_thread(move || {
            // Celui qui attendait a pu renoncer : l'envoi perdu est sans conséquence.
            let _ = envoi.send(partir(&cible, &fichiers));
        })
        .map_err(|_| refus())?;
    retour.recv_timeout(Duration::from_secs(5)).map_err(|_| refus())?
}

fn partir(fenetre: &WebviewWindow, fichiers: &[PathBuf]) -> Result<(), Erreur> {
    let mtm = MainThreadMarker::new().ok_or_else(refus)?;
    // Pas `ns_window()` : suivi de `contentView()`, il fait perdre une prise à la vue à chaque appel (mesuré, Tauri 2.11.5, macOS 27.4).
    let brut = fenetre.ns_view().map_err(|_| refus())?;
    // SAFETY: Tauri rend une NSView vivante tant que la fenêtre existe, on est sur le fil principal, et on la garde nous-mêmes.
    let vue = unsafe { Retained::retain(brut.cast::<NSView>()) }.ok_or_else(refus)?;
    let ns = vue.window().ok_or_else(refus)?;
    let ici = ns.mouseLocationOutsideOfEventStream();
    let evenement = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseDragged, ici, NSEventModifierFlags::empty(), 0.0, ns.windowNumber(), None, 0, 1, 1.0,
    )
    .ok_or_else(refus)?;
    let elements: Vec<_> = fichiers
        .iter()
        .map(|fichier| {
            let nom = NSString::from_str(&fichier.to_string_lossy());
            let adresse = NSURL::fileURLWithPath(&nom);
            let element = NSDraggingItem::initWithPasteboardWriter(NSDraggingItem::alloc(), ProtocolObject::from_ref(&*adresse));
            let icone = NSWorkspace::sharedWorkspace().iconForFile(&nom);
            let cadre = NSRect::new(NSPoint::new(ici.x - 32.0, ici.y - 32.0), NSSize::new(64.0, 64.0));
            // SAFETY: une NSImage est un contenu accepté.
            unsafe { element.setDraggingFrame_contents(cadre, Some(&icone)) };
            element
        })
        .collect();
    if EN_COURS.swap(true, Ordering::SeqCst) {
        return Err(Erreur::new(CodeErreur::Occupe, dit!("Un glisser est déjà en cours. Termine-le, puis recommence.")));
    }
    let elements = NSArray::from_retained_slice(&elements);
    // La séance ne garde pas sa source : on en tient une, la même pour tous les glissers.
    let depart = SOURCE.with(|cellule| {
        // SAFETY: `init` de NSObject, sur une instance tout juste allouée.
        let source = cellule.get_or_init(|| unsafe { msg_send![Source::alloc(mtm), init] });
        objc2::exception::catch(std::panic::AssertUnwindSafe(|| -> Option<Retained<NSDraggingSession>> {
            // SAFETY: mêmes types que la fonction de la bibliothèque, qui, elle, plante quand macOS répond « rien ».
            unsafe { msg_send![&*vue, beginDraggingSessionWithItems: &*elements, event: &*evenement, source: &**source] }
        }))
    });
    if matches!(depart, Ok(Some(_))) {
        return Ok(());
    }
    EN_COURS.store(false, Ordering::SeqCst);
    Err(refus())
}
