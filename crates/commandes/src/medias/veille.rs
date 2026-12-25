//! Un seul fil, qui n'existe que s'il a quelque chose à attendre : grouper les annonces, et revoir les fichiers en écriture.
use super::{connues, Medias};
use crate::cache::cle;
use crate::sources::Trace;
use regie_formats::{Evenement, Id};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

const ENTRE_DEUX_ANNONCES: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(super) struct Veille {
    pub active: bool,
    pub fermee: bool,
    a_dire: BTreeSet<Id>,
    dit: Option<Instant>,
}

impl Veille {
    pub(super) fn annoncer(&mut self, videos: BTreeSet<Id>) {
        self.a_dire.extend(videos);
    }

    fn prochaine_annonce(&self) -> Option<Instant> {
        (!self.a_dire.is_empty()).then(|| self.dit.map_or_else(Instant::now, |dit| dit + ENTRE_DEUX_ANNONCES))
    }
}

impl Medias {
    /// À appeler après avoir demandé un regard ou une annonce, verrou rendu.
    pub(super) fn veiller(self: &Arc<Self>) {
        {
            let mut memoire = self.memoire();
            let rien = memoire.veille.a_dire.is_empty() && memoire.regards.prochain().is_none();
            if memoire.veille.active || memoire.veille.fermee || rien {
                return;
            }
            memoire.veille.active = true;
        }
        let moi = Arc::clone(self);
        if let Err(panne) = std::thread::Builder::new().spawn(move || moi.tourner()) {
            eprintln!("veille non lancée : {:?}", panne.kind());
            self.memoire().veille.active = false;
        }
    }

    fn tourner(self: Arc<Self>) {
        loop {
            let mut memoire = self.memoire();
            let prochain = [memoire.veille.prochaine_annonce(), memoire.regards.prochain()].into_iter().flatten().min();
            let Some(prochain) = prochain.filter(|_| !memoire.veille.fermee) else {
                memoire.veille.active = false;
                self.reveil.notify_all();
                return;
            };
            let attente = prochain.saturating_duration_since(Instant::now());
            if !attente.is_zero() {
                drop(self.reveil.wait_timeout(memoire, attente).unwrap_or_else(|e| e.into_inner()));
                continue;
            }
            let echus = memoire.regards.echus();
            let annonce = memoire.veille.prochaine_annonce().is_some_and(|quand| quand <= Instant::now()).then(|| {
                memoire.veille.dit = Some(Instant::now());
                std::mem::take(&mut memoire.veille.a_dire)
            });
            drop(memoire);
            if let Some(videos) = annonce {
                self.annonces.dire(Evenement::Videos { videos: Some(videos.into_iter().collect()) });
            }
            for (chemin, vue, en_ecriture, videos) in echus {
                self.revoir(&chemin, vue, en_ecriture, videos);
            }
            self.lancer_le_lot();
        }
    }

    /// Bouge-t-il encore ? Sans lancer de programme tant qu'il bouge.
    fn revoir(&self, chemin: &Path, vue: Trace, en_ecriture: bool, videos: BTreeSet<Id>) {
        let trace = chemin.metadata().ok().filter(|m| m.is_file()).map(|m| Trace::new(&m));
        let mut memoire = self.memoire();
        let change = match trace {
            None => {
                memoire.regards.oublier(chemin);
                true
            }
            Some(trace) if trace != vue => memoire.regards.revoir(chemin, trace, true, videos.clone()),
            // Déjà mesuré, et illisible : on attend de voir s'il change, sans le remesurer.
            Some(trace) if memoire.connues.trouver(&cle(connues::RECETTE, chemin, trace.octets, trace.modifie)).is_some() => memoire.regards.revoir(chemin, trace, en_ecriture, videos.clone()),
            Some(_) => {
                memoire.file.ajouter(chemin.to_owned(), videos.clone(), true);
                false
            }
        };
        if change {
            memoire.veille.annoncer(videos);
        }
    }
}
