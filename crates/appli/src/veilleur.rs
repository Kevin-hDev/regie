//! Un seul fil regarde de temps en temps : la sauvegarde du jour, ce qu'il faut dire à l'utilisateur, et si Régie sert encore quand elle n'a pas de fenêtre.
use crate::fermeture::Fermeture;
use crate::notifications::Notifications;
use crate::sommeil::SansFenetre;
use regie_commandes::{Nouvelles, Regie};
use std::io;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// Réveillée par une IA : sans une demande pendant ce temps, et sans travail en cours, plus personne n'a besoin d'elle.
const REPOS: Duration = Duration::from_secs(600);
const REGARD_SANS_FENETRE: Duration = Duration::from_secs(15);
const REGARD: Duration = Duration::from_secs(30);

/// Une sauvegarde ratée recopie tout à chaque essai : on attend de plus en plus, sans jamais abandonner.
const ATTENTE: Duration = Duration::from_secs(60);
const ATTENTE_MAX: Duration = Duration::from_secs(3600);

#[derive(Default)]
struct Essais {
    rates: u32,
    dernier: Option<Instant>,
}

impl Essais {
    fn attente(&self) -> Duration {
        match self.rates {
            0 => Duration::ZERO,
            rates => ATTENTE.saturating_mul(2u32.saturating_pow(rates - 1)).min(ATTENTE_MAX),
        }
    }

    fn permis(&self, maintenant: Instant) -> bool {
        self.dernier.is_none_or(|dernier| maintenant.duration_since(dernier) >= self.attente())
    }

    fn noter(&mut self, reussi: bool, maintenant: Instant) {
        self.rates = if reussi { 0 } else { self.rates.saturating_add(1) };
        self.dernier = Some(maintenant);
    }
}

pub(crate) fn veiller(appli: &AppHandle, regie: Arc<Regie>, notifications: Arc<Notifications>) -> io::Result<()> {
    let appli = appli.clone();
    thread::Builder::new().name("veilleur".into()).spawn(move || {
        let sans_fenetre = || appli.state::<SansFenetre>().encore();
        let mut sauvegardes = Essais::default();
        loop {
            if sans_fenetre() && !regie.sert_une_ia(REPOS) {
                return appli.state::<Fermeture>().lancer();
            }
            thread::sleep(if sans_fenetre() { REGARD_SANS_FENETRE } else { REGARD });
            if appli.state::<Fermeture>().lancee() {
                return;
            }
            sauvegarder(&regie, &mut sauvegardes);
            // Sans fenêtre, rien ne se dit : les nouvelles attendent la prochaine Régie ouverte.
            if !sans_fenetre() {
                notifications.montrer(appli.state::<Nouvelles>().prendre(&regie, devant(&appli)));
            }
        }
    })?;
    Ok(())
}

fn sauvegarder(regie: &Regie, essais: &mut Essais) {
    if !essais.permis(Instant::now()) {
        return;
    }
    let faite = regie.sauvegarder_du_jour();
    if let Err(erreur) = &faite {
        eprintln!("sauvegarde du jour ratée : {:?}", erreur.code);
    }
    essais.noter(faite.is_ok(), Instant::now());
}

/// L'utilisateur regarde une fenêtre de Régie.
fn devant(appli: &AppHandle) -> bool {
    appli.webview_windows().values().any(|fenetre| fenetre.is_focused().unwrap_or(false))
}

/// L'utilisateur quitte la fenêtre des yeux : ce qui s'est passé jusque-là, il vient de le voir.
pub(crate) fn tout_vu(appli: &AppHandle) {
    if let Some(regie) = appli.try_state::<Arc<Regie>>() {
        let (regie, appli) = (Arc::clone(&regie), appli.clone());
        tauri::async_runtime::spawn_blocking(move || appli.state::<Nouvelles>().prendre(&regie, true));
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn apres_une_sauvegarde_ratee_l_attente_double_jusqu_a_une_heure() {
        let (mut essais, debut) = (Essais::default(), Instant::now());
        assert!(essais.permis(debut));
        let attentes: Vec<u64> = (0..9)
            .map(|_| {
                essais.noter(false, debut);
                essais.attente().as_secs()
            })
            .collect();
        assert_eq!(attentes, [60, 120, 240, 480, 960, 1920, 3600, 3600, 3600]);
        assert!(!essais.permis(debut + Duration::from_secs(3599)) && essais.permis(debut + Duration::from_secs(3600)));
        essais.rates = u32::MAX;
        essais.noter(false, debut);
        assert_eq!(essais.attente(), ATTENTE_MAX);
        essais.noter(true, debut);
        assert!(essais.permis(debut));
    }
}
