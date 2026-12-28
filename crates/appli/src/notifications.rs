//! Les notifications du Mac. Hors d'une appli, macOS fait tomber le programme qui les demande : Régie n'y touche alors jamais.
use crate::demarrage::{annoncer, ramener};
use crate::remplacer;
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{define_class, msg_send, AllocAnyThread, DefinedClass};
use objc2_foundation::{NSBundle, NSError, NSObject, NSObjectProtocol, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent, UNNotification, UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse, UNNotificationSettings, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};
use regie_commandes::Nouvelle;
use regie_formats::{Autorisation, Evenement};
use std::panic::AssertUnwindSafe;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tauri::AppHandle;

/// L'utilisateur peut répondre des heures plus tard : ce qui attendait n'est alors plus une nouvelle.
const FRAICHES: Duration = Duration::from_secs(300);

define_class!(
    // SAFETY: NSObject n'impose rien à ses sous-classes.
    #[unsafe(super(NSObject))]
    #[name = "RegieNotifications"]
    #[ivars = AppHandle]
    struct Delegue;
    // SAFETY: le protocole d'objet est fourni par NSObject.
    unsafe impl NSObjectProtocol for Delegue {}
    // SAFETY: les deux méthodes ont la signature du protocole de macOS.
    unsafe impl UNUserNotificationCenterDelegate for Delegue {
        // SAFETY: sélecteur et types du protocole. Sans cette réponse, macOS tait les nouvelles d'une appli active dont la fenêtre est fermée.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn avant(&self, _c: &UNUserNotificationCenter, _n: &UNNotification, suite: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>) {
            suite.call((UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::List,));
        }
        // SAFETY: sélecteur et types du protocole.
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn cliquee(&self, _c: &UNUserNotificationCenter, _r: &UNNotificationResponse, suite: &DynBlock<dyn Fn()>) {
            ramener(self.ivars());
            suite.call(());
        }
    }
);

pub(crate) struct Notifications {
    appli: AppHandle,
    possibles: bool,
    /// macOS ne répond pas tout de suite : ce qu'il a dit la dernière fois.
    etat: Mutex<Autorisation>,
}

impl Notifications {
    pub(crate) fn new(appli: &AppHandle) -> Arc<Self> {
        let possibles = remplacer::programme().is_some() && NSBundle::mainBundle().bundleIdentifier().is_some();
        let etat = if possibles { Autorisation::ADemander } else { Autorisation::Refusees };
        let nous = Arc::new(Self { appli: appli.clone(), possibles, etat: Mutex::new(etat) });
        if let Some(centre) = nous.centre() {
            // SAFETY: `init` de NSObject, sur une instance tout juste allouée et déjà remplie.
            let delegue: Retained<Delegue> = unsafe { msg_send![super(Delegue::alloc().set_ivars(appli.clone())), init] };
            centre.setDelegate(Some(ProtocolObject::from_ref(&*delegue)));
            // Le centre ne le garde pas, et il doit vivre autant que Régie.
            std::mem::forget(delegue);
            nous.relire(&centre);
        }
        nous
    }

    fn centre(&self) -> Option<Retained<UNUserNotificationCenter>> {
        if !self.possibles {
            return None;
        }
        objc2::exception::catch(AssertUnwindSafe(UNUserNotificationCenter::currentNotificationCenter)).map_err(|_| eprintln!("le Mac refuse à Régie ses notifications")).ok()
    }

    /// Le dernier état connu. S'il a changé depuis, les écrans l'apprennent par une annonce.
    pub(crate) fn etat(self: &Arc<Self>) -> Autorisation {
        if let Some(centre) = self.centre() {
            self.relire(&centre);
        }
        *self.etat.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn relire(self: &Arc<Self>, centre: &UNUserNotificationCenter) {
        let nous = Arc::clone(self);
        let suite = RcBlock::new(move |reglages: NonNull<UNNotificationSettings>| {
            // SAFETY: macOS prête ces réglages le temps de cet appel.
            nous.noter(lue(unsafe { reglages.as_ref() }.authorizationStatus()));
        });
        centre.getNotificationSettingsWithCompletionHandler(&suite);
    }

    fn noter(&self, neuf: Autorisation) {
        let ancien = std::mem::replace(&mut *self.etat.lock().unwrap_or_else(PoisonError::into_inner), neuf);
        if ancien != neuf {
            annoncer(&self.appli, Evenement::Preferences);
        }
    }

    /// Faux : cette Régie ne peut pas en montrer.
    pub(crate) fn demander(self: &Arc<Self>) -> bool {
        self.autoriser(Vec::new())
    }

    /// La toute première pose d'abord la question à l'utilisateur ; macOS ne la repose jamais.
    pub(crate) fn montrer(self: &Arc<Self>, nouvelles: Vec<Nouvelle>) {
        if !nouvelles.is_empty() {
            self.autoriser(nouvelles);
        }
    }

    fn autoriser(self: &Arc<Self>, nouvelles: Vec<Nouvelle>) -> bool {
        let Some(centre) = self.centre() else { return false };
        let (nous, debut) = (Arc::clone(self), Instant::now());
        let suite = RcBlock::new(move |oui: Bool, panne: *mut NSError| {
            dire_panne("autorisation de prévenir", panne);
            let Some(centre) = nous.centre() else { return };
            nous.relire(&centre);
            if oui.as_bool() && debut.elapsed() < FRAICHES {
                nouvelles.iter().for_each(|nouvelle| envoyer(&centre, nouvelle));
            }
        });
        centre.requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert, &suite);
        true
    }
}

fn lue(statut: UNAuthorizationStatus) -> Autorisation {
    match statut {
        UNAuthorizationStatus::NotDetermined => Autorisation::ADemander,
        UNAuthorizationStatus::Denied => Autorisation::Refusees,
        _ => Autorisation::Permises,
    }
}

fn envoyer(centre: &UNUserNotificationCenter, nouvelle: &Nouvelle) {
    static RANG: AtomicU64 = AtomicU64::new(0);
    let contenu = UNMutableNotificationContent::new();
    contenu.setTitle(&NSString::from_str(&nouvelle.titre));
    contenu.setBody(&NSString::from_str(&nouvelle.texte));
    // Deux notifications du même nom se remplaceraient, celles d'une Régie précédente comprises.
    let nom = format!("{}-{}", std::process::id(), RANG.fetch_add(1, Ordering::Relaxed));
    let demande = UNNotificationRequest::requestWithIdentifier_content_trigger(&NSString::from_str(&nom), &contenu, None);
    centre.addNotificationRequest_withCompletionHandler(&demande, Some(&RcBlock::new(|panne| dire_panne("notification", panne))));
}

/// Le code seul : le message du Mac pourrait reprendre le texte.
fn dire_panne(quoi: &str, panne: *mut NSError) {
    // SAFETY: macOS donne une adresse nulle quand tout va bien, sinon une erreur valable le temps de cet appel.
    if let Some(panne) = unsafe { panne.as_ref() } {
        eprintln!("{quoi} refusée : {:?}", panne.code());
    }
}

#[cfg(test)]
mod essais {
    use objc2::ClassType;

    /// À la première utilisation, objc2 compare nos deux méthodes au protocole du Mac et s'arrête au moindre écart. Le centre n'est pas appelé.
    #[test]
    fn macos_reconnait_les_methodes_du_delegue() {
        assert_eq!(super::Delegue::class().name().to_str(), Ok("RegieNotifications"));
    }
}
