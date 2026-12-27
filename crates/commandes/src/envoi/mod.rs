//! L'envoi au téléphone : une page sur le réseau local, le temps de prendre des fichiers. Un seul à la fois.
mod legendes;
mod ouvrir;

pub(crate) use ouvrir::ouvrir;

use regie_langues::dit;
use crate::annonces::Annonces;
use crate::erreurs::refus;
use regie_formats::{CodeErreur, EnvoiVu, Erreur, Evenement, Fait};
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// L'adresse de cet ordinateur sur son réseau local, cherchée à chaque envoi. Donnée de l'extérieur, comme la corbeille :
/// ni les essais ni le banc n'ouvrent rien sur le Wi-Fi.
pub type AdresseLocale = Box<dyn Fn() -> Option<Ipv4Addr> + Send + Sync>;

/// Un envoi rend la main en moins d'une demi-seconde.
const FIN_MAX: Duration = Duration::from_secs(2);

struct EnCours {
    vu: EnvoiVu,
    /// Demande sa fin, et dit de quel envoi il s'agit.
    ferme: Arc<AtomicBool>,
}

pub(crate) struct Envois {
    en_cours: Mutex<Option<EnCours>>,
    fini: Condvar,
    annonces: Arc<Annonces>,
    duree: Duration,
}

impl Envois {
    pub(crate) fn new(annonces: Arc<Annonces>, duree: Duration) -> Self {
        Self { en_cours: Mutex::default(), fini: Condvar::new(), annonces, duree }
    }

    fn en_cours(&self) -> MutexGuard<'_, Option<EnCours>> {
        self.en_cours.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn voir(&self) -> Option<EnvoiVu> {
        self.en_cours().as_ref().map(|envoi| envoi.vu.clone())
    }

    pub(crate) fn fermer(&self) -> Result<Fait, Erreur> {
        self.vider().map(|_| Fait { action: None })
    }

    /// Ferme l'envoi en cours et attend que son port soit rendu. Personne ne prend la place tant que ce verrou est tenu.
    fn vider(&self) -> Result<MutexGuard<'_, Option<EnCours>>, Erreur> {
        let attente = self.fini.wait_timeout_while(self.en_cours(), FIN_MAX, |place| {
            if let Some(envoi) = place {
                envoi.ferme.store(true, Ordering::Relaxed);
            }
            place.is_some()
        });
        let (place, _) = attente.unwrap_or_else(|e| e.into_inner());
        if place.is_some() {
            return Err(refus(CodeErreur::Occupe, dit!("La page du téléphone met du temps à se fermer. Attends un instant, puis recommence.")));
        }
        Ok(place)
    }

    /// Change ce qu'on voit de cet envoi, et le dit. Un autre a pu prendre sa place : il reste comme il est.
    fn changer(&self, ferme: &Arc<AtomicBool>, changement: impl FnOnce(&mut EnvoiVu)) {
        if let Some(envoi) = self.en_cours().as_mut().filter(|envoi| Arc::ptr_eq(&envoi.ferme, ferme)) {
            changement(&mut envoi.vu);
        }
        self.annonces.dire(Evenement::Envoi);
    }
}

/// Rend la place quoi qu'il arrive au travail : fini, tombé, ou jamais commencé.
struct Tenue {
    envois: Arc<Envois>,
    ferme: Arc<AtomicBool>,
}

impl Drop for Tenue {
    fn drop(&mut self) {
        self.envois.en_cours().take_if(|envoi| Arc::ptr_eq(&envoi.ferme, &self.ferme));
        self.envois.fini.notify_all();
        self.envois.annonces.dire(Evenement::Envoi);
    }
}
