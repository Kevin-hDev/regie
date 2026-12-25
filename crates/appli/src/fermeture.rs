//! Fermer proprement, mais fermer : un fil créé d'avance force la sortie si le travail ne rend pas la main.
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub(crate) const DELAI: Duration = Duration::from_secs(8);

pub(crate) struct Fermeture {
    travail: Sender<()>,
    filet: Sender<()>,
    finie: Mutex<Receiver<()>>,
    lancee: AtomicBool,
    faite: Arc<AtomicBool>,
    delai: Duration,
}

impl Fermeture {
    /// `fermer` puis `puis` sur un fil ; `forcer` sur un autre, `delai` après la demande.
    pub(crate) fn preparer(delai: Duration, fermer: impl FnOnce() + Send + 'static, puis: impl FnOnce() + Send + 'static, forcer: impl FnOnce() + Send + 'static) -> io::Result<Self> {
        let (travail, ordre) = channel();
        let (filet, alerte) = channel();
        let (dire_finie, finie) = channel();
        let faite = Arc::new(AtomicBool::new(false));
        let marque = faite.clone();
        thread::Builder::new().name("fermeture".into()).spawn(move || {
            if ordre.recv().is_ok() {
                fermer();
                marque.store(true, Ordering::SeqCst);
                // Personne n'attend forcément : un envoi sans destinataire est normal.
                let _ = dire_finie.send(());
                puis();
            }
        })?;
        thread::Builder::new().name("filet".into()).spawn(move || {
            if alerte.recv().is_ok() {
                thread::sleep(delai);
                forcer();
            }
        })?;
        Ok(Self { travail, filet, finie: Mutex::new(finie), lancee: AtomicBool::new(false), faite, delai })
    }

    pub(crate) fn faite(&self) -> bool {
        self.faite.load(Ordering::SeqCst)
    }

    pub(crate) fn lancee(&self) -> bool {
        self.lancee.load(Ordering::SeqCst)
    }

    /// Sans effet la seconde fois : chaque fil ne lit qu'un ordre.
    pub(crate) fn lancer(&self) {
        self.lancee.store(true, Ordering::SeqCst);
        // Un envoi refusé veut dire que le fil a déjà fini.
        let _ = self.filet.send(());
        let _ = self.travail.send(());
    }

    pub(crate) fn attendre(&self) {
        if !self.faite() && self.finie.lock().unwrap_or_else(|e| e.into_inner()).recv_timeout(self.delai).is_err() {
            eprintln!("fermeture non terminée à temps");
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn preparer(fermer: impl FnOnce() + Send + 'static) -> (Fermeture, Receiver<&'static str>) {
        let (dire, entendu) = channel();
        let autre = dire.clone();
        let fermeture = Fermeture::preparer(Duration::from_millis(200), fermer, move || { let _ = dire.send("sorti"); }, move || { let _ = autre.send("forcé"); }).unwrap();
        (fermeture, entendu)
    }

    #[test]
    fn ferme_une_seule_fois_puis_sort() {
        let (fermeture, entendu) = preparer(|| {});
        assert!(!fermeture.faite());
        fermeture.lancer();
        fermeture.lancer();
        fermeture.attendre();
        assert!(fermeture.faite());
        assert_eq!(entendu.recv_timeout(Duration::from_secs(2)), Ok("sorti"));
    }

    /// Une seconde ouverture pendant ce temps ne doit pas ramener la fenêtre.
    #[test]
    fn la_fermeture_se_sait_des_la_demande_et_pas_seulement_une_fois_faite() {
        let (_retenir, bloque) = channel::<()>();
        let (fermeture, _entendu) = preparer(move || { let _ = bloque.recv(); });
        assert!(!fermeture.lancee());
        fermeture.lancer();
        assert!(fermeture.lancee() && !fermeture.faite());
    }

    #[test]
    fn un_travail_bloque_n_empeche_pas_de_sortir() {
        let (_retenir, bloque) = channel::<()>();
        let (fermeture, entendu) = preparer(move || { let _ = bloque.recv(); });
        fermeture.lancer();
        assert_eq!(entendu.recv_timeout(Duration::from_secs(2)), Ok("forcé"));
        fermeture.attendre();
        assert!(!fermeture.faite());
    }
}
