//! Les notifications de Windows. Elles partent au nom que l'installateur a posé sur le raccourci de Régie : sans lui, Windows les tait.
use crate::demarrage::ramener;
use crate::{remplacer, xml};
use regie_commandes::Nouvelle;
use regie_formats::Autorisation;
use std::sync::Arc;
use tauri::AppHandle;
use windows::core::{IInspectable, Result, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager, ToastNotifier};

pub(crate) struct Notifications {
    appli: AppHandle,
    /// Aucun, quand Régie n'est pas installée.
    nom: Option<HSTRING>,
}

impl Notifications {
    pub(crate) fn new(appli: &AppHandle) -> Arc<Self> {
        let nom = remplacer::programme().map(|_| HSTRING::from(appli.config().identifier.as_str()));
        Arc::new(Self { appli: appli.clone(), nom })
    }

    fn guichet(&self) -> Option<ToastNotifier> {
        ToastNotificationManager::CreateToastNotifierWithId(self.nom.as_ref()?).map_err(|cause| eprintln!("Windows refuse à Régie ses notifications : {:?}", cause.code())).ok()
    }

    pub(crate) fn etat(&self) -> Autorisation {
        match self.guichet().map(|guichet| guichet.Setting()) {
            // Avant la toute première, Windows ne connaît pas encore Régie et répond par une erreur : rien ne l'empêche.
            Some(Ok(NotificationSetting::Enabled) | Err(_)) => Autorisation::Permises,
            _ => Autorisation::Refusees,
        }
    }

    /// Windows les permet d'office : rien à demander. Faux : cette Régie ne peut pas en montrer.
    pub(crate) fn demander(&self) -> bool {
        self.nom.is_some()
    }

    pub(crate) fn montrer(&self, nouvelles: Vec<Nouvelle>) {
        let Some(guichet) = self.guichet().filter(|_| !nouvelles.is_empty()) else { return };
        for nouvelle in &nouvelles {
            if let Err(cause) = self.envoyer(&guichet, nouvelle) {
                eprintln!("notification refusée : {:?}", cause.code());
            }
        }
    }

    fn envoyer(&self, guichet: &ToastNotifier, nouvelle: &Nouvelle) -> Result<()> {
        let carte = XmlDocument::new()?;
        carte.LoadXml(&HSTRING::from(xml::carte(&nouvelle.titre, &nouvelle.texte)))?;
        let notification = ToastNotification::CreateToastNotification(&carte)?;
        let appli = self.appli.clone();
        notification.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, _| {
            ramener(&appli);
            Ok(())
        }))?;
        guichet.Show(&notification)
    }
}
