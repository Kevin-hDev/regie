//! Mesurer ce qui manque : un seul travail pour tout ce qui attend, deux fichiers à la fois.
use super::connues::{self, ecrire_connues, Connue};
use super::regards::{juger, Verdict};
use super::{affiche, mesurer::mesurer, Medias};
use crate::cache::cle;
use crate::programmes::Echec;
use crate::sources::{dans_le_nuage, Trace};
use crate::travaux::Suivi;
use regie_formats::{Erreur, GenreTravail};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread::{scope, Builder};

/// Coupé au milieu d'un gros lot, on ne refait que les derniers.
const GARDER_TOUS_LES: usize = 200;

enum Issue {
    /// `neuf` : les écrans ont quelque chose à relire. Sinon ils redemanderaient la liste, qui relancerait la même affiche ratée, sans fin.
    Garder { trace: Trace, cle: String, connue: Connue, encore: bool, neuf: bool },
    Revoir { trace: Trace, en_ecriture: bool },
    /// Parti, arrêté, ou FFprobe n'a pas pu démarrer : rien à retenir.
    Rien,
}

/// Rend la file libre quoi qu'il arrive au travail, même s'il a été arrêté avant d'avoir commencé.
struct Lot {
    medias: Arc<Medias>,
    mene: bool,
}

impl Lot {
    fn mener(mut self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        self.medias.mener_le_lot(suivi);
        // Arrêté par l'utilisateur : le prochain affichage de la liste ne doit pas tout relancer.
        suivi.continuer().inspect_err(|_| self.medias.memoire().file.en_pause = true)?;
        self.mene = true;
        Ok(())
    }
}

impl Drop for Lot {
    fn drop(&mut self) {
        let mut garde = self.medias.memoire();
        let memoire = &mut *garde;
        (memoire.file.en_route, memoire.file.faits) = (false, 0);
        if self.mene {
            drop(garde);
            // Ceux qu'on a demandés pendant que ce lot finissait.
            return self.medias.lancer_le_lot();
        }
        // Ce qui reste n'aura pas été regardé. L'oublier partout : surveillé sans être en file, un fichier ne serait plus jamais mesuré.
        for chemin in memoire.file.ordre.drain(..) {
            memoire.file.attendus.remove(&chemin);
            memoire.regards.oublier(&chemin);
        }
    }
}

fn trace(chemin: &Path) -> Option<Trace> {
    chemin.metadata().ok().filter(|m| m.is_file() && !dans_le_nuage(m)).map(|m| Trace::new(&m))
}

impl Medias {
    pub(super) fn lancer_le_lot(self: &Arc<Self>) {
        {
            let file = &mut self.memoire().file;
            if file.en_route || file.ordre.is_empty() {
                return;
            }
            file.en_route = true;
        }
        let lot = Lot { medias: Arc::clone(self), mene: false };
        // Refusé à la fermeture, ou si cent travaux attendent : `lot` est alors lâché, et la file avec lui.
        let _refuse = self.travaux.lancer(GenreTravail::Mesurer, None, None, |suivi| lot.mener(suivi).map(|()| None));
    }

    fn mener_le_lot(self: &Arc<Self>, suivi: &Suivi<'_>) {
        scope(|fils| {
            if let Err(panne) = Builder::new().spawn_scoped(fils, || self.vider(suivi)) {
                eprintln!("un seul fil pour mesurer : {:?}", panne.kind());
            }
            self.vider(suivi);
        });
        self.garder_les_mesures();
    }

    fn garder_les_mesures(&self) {
        let (lieu, contenu) = self.memoire().connues.a_ecrire();
        ecrire_connues(&lieu, contenu);
    }

    fn vider(self: &Arc<Self>, suivi: &Suivi<'_>) {
        while suivi.continuer().is_ok() {
            let suivant = {
                let file = &mut self.memoire().file;
                file.ordre.pop_front().map(|chemin| (file.attendus.get(&chemin).is_some_and(|a| a.affiche), chemin))
            };
            let Some((affiche, chemin)) = suivant else { return };
            let issue = self.regarder(&chemin, affiche, suivi.arret);
            let (faits, reste) = self.ranger(&chemin, issue);
            suivi.avancer(faits as f64 / (faits + reste).max(1) as f64);
            if faits % GARDER_TOUS_LES == 0 {
                self.garder_les_mesures();
            }
        }
    }

    fn regarder(&self, chemin: &Path, affiche: bool, arret: &AtomicBool) -> Issue {
        let Some(avant) = trace(chemin) else { return Issue::Rien };
        let cle_de = |recette| cle(recette, chemin, avant.octets, avant.modifie);
        let cle_mesures = cle_de(connues::RECETTE);
        let deja = self.memoire().connues.trouver(&cle_mesures).cloned();
        let mut neuf = deja.is_none();
        let mesures = match deja {
            Some(connue) => connue.mesures,
            None => match mesurer(&self.programmes, chemin, arret) {
                Ok(mesures) => Some(mesures),
                Err(Echec::Refuse) => None,
                Err(Echec::Arrete | Echec::Absent | Echec::TropLong | Echec::Disque(_)) => return Issue::Rien,
            },
        };
        let Some(apres) = trace(chemin) else { return Issue::Rien };
        let vu = self.memoire().regards.trace(chemin);
        let encore = match juger(avant, apres, vu, mesures.is_some()) {
            Verdict::Revoir { en_ecriture } => return Issue::Revoir { trace: apres, en_ecriture },
            Verdict::Garder { encore } => encore,
        };
        let mut connue = Connue::new(mesures, false);
        if affiche && connue.a_une_image() {
            let duree_s = connue.mesures.as_ref().map_or(0.0, |m| m.duree_s);
            let tiree = affiche::tirer(&self.cache, &self.programmes, &cle_de(affiche::RECETTE), chemin, duree_s, arret);
            // Un disque plein, un arrêt ou un disque lent ne dit rien de la vidéo : on réessaiera à la prochaine demande.
            connue.sans_affiche = matches!(tiree, Err(Echec::Refuse));
            neuf |= tiree.is_ok();
        }
        Issue::Garder { trace: apres, cle: cle_mesures, connue, encore, neuf }
    }

    /// Rend combien sont faits et combien attendent.
    fn ranger(self: &Arc<Self>, chemin: &Path, issue: Issue) -> (usize, usize) {
        let mut memoire = self.memoire();
        let mut videos = memoire.file.attendus.remove(chemin).map(|a| a.videos).unwrap_or_default();
        memoire.file.faits += 1;
        let compte = (memoire.file.faits, memoire.file.ordre.len());
        let change = match issue {
            Issue::Rien => {
                memoire.regards.oublier(chemin);
                false
            }
            Issue::Garder { trace, cle, connue, encore, neuf } => {
                memoire.connues.garder(cle, connue);
                if encore {
                    memoire.regards.revoir(chemin, trace, false, videos.clone());
                } else {
                    videos.extend(memoire.regards.oublier(chemin));
                }
                neuf
            }
            Issue::Revoir { trace, en_ecriture } => memoire.regards.revoir(chemin, trace, en_ecriture, videos.clone()),
        };
        if change {
            memoire.veille.annoncer(videos);
        }
        drop(memoire);
        self.reveil.notify_all();
        self.veiller();
        compte
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::medias::Demande;

    #[test]
    fn un_fichier_demande_pendant_que_le_lot_finit_n_est_pas_perdu() {
        let banc = crate::essais::Banc::nu();
        let medias = &banc.regie.medias;
        let chemin = banc.chemin("film.mp4");
        std::fs::write(&chemin, "x").unwrap();
        std::fs::File::options().write(true).open(&chemin).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        let demande = Demande { trace: trace(&chemin).unwrap(), chemin, video: Some(crate::horloge::nouvel_id()), affiche: false };
        medias.memoire().file.en_route = true;
        medias.memoire().file.demander(demande);
        drop(Lot { medias: Arc::clone(medias), mene: true });
        let debut = std::time::Instant::now();
        while !medias.memoire().file.attendus.is_empty() {
            assert!(debut.elapsed().as_secs() < 5, "jamais regardé");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}
