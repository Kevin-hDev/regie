//! Le registre de tout ce qui dure. Rien de long ne démarre hors de lui : c'est lui qui montre, arrête et attend.
mod file;
mod suivi;

pub(crate) use suivi::Suivi;

use regie_langues::dit;
use crate::annonces::Annonces;
use crate::auteur::Lot;
use crate::erreurs::refus;
use crate::journal::{Journal, Ligne};
use crate::programmes::arrete;
use file::{Place, Registre};
use regie_formats::{Auteur, CodeErreur, Erreur, EtatTravail, Evenement, GenreTravail, Id, Travail};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub(crate) struct Travaux {
    registre: Mutex<Registre>,
    change: Condvar,
    annonces: Arc<Annonces>,
    journal: Arc<Journal>,
}

fn ferme() -> Erreur {
    refus(CodeErreur::Arrete, dit!("Régie est en train de se fermer. Relance-la."))
}

impl Travaux {
    pub(crate) fn new(annonces: Arc<Annonces>, journal: Arc<Journal>) -> Self {
        Self { registre: Mutex::default(), change: Condvar::new(), annonces, journal }
    }

    fn registre(&self) -> MutexGuard<'_, Registre> {
        self.registre.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn liste(&self) -> Vec<Travail> {
        self.registre().places.iter().map(|p| p.travail.clone()).collect()
    }

    pub(crate) fn en_cours(&self) -> bool {
        self.liste().iter().any(|t| matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. }))
    }

    /// Un travail de ce genre attend ou avance.
    pub(crate) fn en_route(&self, genre: GenreTravail) -> bool {
        self.liste().iter().any(|t| t.genre == genre && matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. }))
    }

    /// Un travail d'un autre genre attend ou avance.
    pub(crate) fn autres_que(&self, genre: GenreTravail) -> bool {
        self.liste().iter().any(|t| t.genre != genre && matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. }))
    }

    /// De quoi refuser un lot entier avant d'en lancer le premier.
    pub(crate) fn place_pour(&self, nombre: usize) -> Result<(), Erreur> {
        self.registre().verifier(nombre)
    }

    /// Le travail s'arrête de lui-même dès qu'il voit la demande ; c'est lui qui annonce sa fin.
    pub(crate) fn arreter(&self, id: &Id) -> Result<(), Erreur> {
        let registre = self.registre();
        let place = registre.places.iter().find(|p| p.travail.id == *id).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce travail est déjà terminé.")))?;
        place.arret.store(true, Ordering::Relaxed);
        self.change.notify_all();
        Ok(())
    }

    /// Inconnu, ou déjà parti : à personne.
    pub(crate) fn de_l_utilisateur(&self, id: &Id) -> bool {
        self.registre().places.iter().any(|p| p.travail.id == *id && p.par == Auteur::Utilisateur)
    }

    pub(crate) fn arreter_genre(&self, genre: GenreTravail) {
        for place in self.registre().places.iter().filter(|p| p.travail.genre == genre) {
            place.arret.store(true, Ordering::Relaxed);
        }
        self.change.notify_all();
    }

    /// Tout ce qu'un lot a encore en route. Le lot, s'il y avait quelque chose à arrêter.
    pub(crate) fn arreter_lot(&self, lot: &Id) -> Option<Lot> {
        let arrete = self.registre().arreter_lot(lot);
        self.change.notify_all();
        arrete
    }

    /// Dans son propre fil. Le même travail (`cle`) déjà en route n'est pas fait deux fois.
    pub(crate) fn lancer(self: &Arc<Self>, genre: GenreTravail, video: Option<Id>, cle: Option<String>, tache: impl FnOnce(&Suivi<'_>) -> Result<Option<String>, Erreur> + Send + 'static) -> Result<Travail, Erreur> {
        let (travail, arret) = {
            let mut registre = self.registre();
            if let Some(deja) = cle.as_ref().and_then(|c| registre.en_route(c)) {
                return Ok(deja);
            }
            registre.inscrire(genre, video, cle, false)?
        };
        self.dire(&travail);
        let (moi, id, qui) = (Arc::clone(self), travail.id.clone(), crate::auteur::qui_agit());
        let fil = std::thread::Builder::new().spawn(move || {
            let _qui = qui.tenir();
            // Son échec est déjà dit, noté et montré par `mener`.
            let _dit = moi.mener(&id, &arret, |suivi| tache(suivi).map(|adresse| ((), adresse)));
        });
        if let Err(panne) = fil {
            self.finir(&travail.id, EtatTravail::Echec { message: dit!("L'ordinateur n'a plus de place pour ce travail. Ferme d'autres programmes, puis recommence.").into() });
            return Err(crate::erreurs::disque(panne));
        }
        Ok(travail)
    }

    /// Sur le fil de l'action qui attend le résultat : visible, arrêtable et attendu comme les autres.
    pub(crate) fn sur_place<T>(&self, genre: GenreTravail, tache: impl FnOnce(&Suivi<'_>) -> Result<T, Erreur>) -> Result<T, Erreur> {
        self.ici(genre, false, tache)
    }

    /// `sur_place`, à côté de la file de son genre : quelqu'un regarde l'écran, et un gros lot peut être devant.
    pub(crate) fn sans_attendre<T>(&self, genre: GenreTravail, tache: impl FnOnce(&Suivi<'_>) -> Result<T, Erreur>) -> Result<T, Erreur> {
        self.ici(genre, true, tache)
    }

    fn ici<T>(&self, genre: GenreTravail, a_part: bool, tache: impl FnOnce(&Suivi<'_>) -> Result<T, Erreur>) -> Result<T, Erreur> {
        let (travail, arret) = self.registre().inscrire(genre, None, None, a_part)?;
        self.dire(&travail);
        self.mener(&travail.id, &arret, |suivi| tache(suivi).map(|rendu| (rendu, None)))
    }

    fn mener<T>(&self, id: &Id, arret: &AtomicBool, tache: impl FnOnce(&Suivi<'_>) -> Result<(T, Option<String>), Erreur>) -> Result<T, Erreur> {
        /// Pose l'état final quoi qu'il arrive : un travail dont le fil est tombé ne reste pas « en cours ».
        struct Fin<'t>(&'t Travaux, &'t Id, EtatTravail);
        impl Drop for Fin<'_> {
            fn drop(&mut self) {
                self.0.finir(self.1, self.2.clone());
            }
        }
        let mut fin = Fin(self, id, EtatTravail::Echec { message: dit!("Régie n'a pas pu finir ce travail. Recommence.").into() });
        let rendu = self.attendre_son_tour(id, arret).and_then(|()| tache(&Suivi::new(self, id, arret)));
        fin.2 = match &rendu {
            Ok((_, adresse)) => EtatTravail::Fini { adresse: adresse.clone() },
            Err(e) if e.code == CodeErreur::Arrete => EtatTravail::Arrete,
            Err(e) => EtatTravail::Echec { message: e.message.clone() },
        };
        rendu.map(|(rendu, _)| rendu)
    }

    fn attendre_son_tour(&self, id: &Id, arret: &AtomicBool) -> Result<(), Erreur> {
        let mut registre = self.registre();
        loop {
            if arret.load(Ordering::Relaxed) {
                return Err(arrete());
            }
            if let Some(travail) = registre.commencer(id) {
                drop(registre);
                self.dire(&travail);
                return Ok(());
            }
            registre = self.change.wait(registre).unwrap_or_else(|e| e.into_inner());
        }
    }

    fn finir(&self, id: &Id, etat: EtatTravail) {
        let mut registre = self.registre();
        let fini = registre.finir(id, etat);
        registre.a_dire += usize::from(fini.is_some());
        drop(registre);
        self.change.notify_all();
        if let Some(travail) = fini {
            self.dire(&travail);
            self.registre().a_dire -= 1;
            self.change.notify_all();
        }
    }

    fn dire(&self, travail: &Travail) {
        let evenement = match &travail.etat {
            EtatTravail::EnAttente => "travail_attend",
            EtatTravail::EnCours { .. } => "travail_commence",
            EtatTravail::Fini { .. } => "travail_fini",
            EtatTravail::Echec { .. } => "travail_echec",
            EtatTravail::Arrete => "travail_arrete",
        };
        self.journal.noter(Ligne { op: &travail.id, evenement, action: None, detail: Some(crate::erreurs::remis().map_or_else(|| format!("{:?}", travail.genre), |remis| format!("{:?} {remis}", travail.genre))) });
        self.annonces.dire(Evenement::Travail { travail: travail.clone() });
    }

    /// L'état du travail une fois fini, ou quand `patience` est passée. `None` : il n'est plus dans la liste.
    pub(crate) fn attendre_la_fin(&self, id: &Id, patience: Duration) -> Option<EtatTravail> {
        let en_route = |registre: &mut Registre| registre.place(id).is_some_and(|p| matches!(p.travail.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. }));
        let (mut registre, _) = self.change.wait_timeout_while(self.registre(), patience, en_route).unwrap_or_else(|e| e.into_inner());
        registre.place(id).map(|p| p.travail.etat.clone())
    }

    /// Plus rien ne démarre, et `tout_arreter`.
    pub(crate) fn fermer(&self, echeance: Instant) -> bool {
        self.registre().ferme = true;
        self.tout_arreter(echeance)
    }

    /// Ce qui est en route s'arrête, et on l'attend. Rend faux si quelque chose tourne encore à l'échéance.
    pub(crate) fn tout_arreter(&self, echeance: Instant) -> bool {
        let mut registre = self.registre();
        registre.places.iter().for_each(|p: &Place| p.arret.store(true, Ordering::Relaxed));
        self.change.notify_all();
        while registre.vivants + registre.a_dire > 0 {
            let reste = echeance.saturating_duration_since(Instant::now());
            if reste == Duration::ZERO {
                return false;
            }
            registre = self.change.wait_timeout(registre, reste).unwrap_or_else(|e| e.into_inner()).0;
        }
        true
    }
}
