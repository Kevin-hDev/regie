//! Le travail, pendant que la page dessine : il attend ses images, dit où elle en est, et voit quand elle se tait.
use super::cours::{Arrivage, Cours};
use super::recevoir::{plus_attendu, Reception};
use crate::erreurs::refus;
use crate::travaux::Suivi;
use regie_formats::{CodeErreur, Erreur};
use regie_langues::dit;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Le temps qu'un arrêt peut mettre à être vu.
const REGARD: Duration = Duration::from_millis(100);

pub(super) enum Suite {
    /// La page a fini son fichier.
    Fichier(PathBuf),
    /// La page envoie des images entières : les coder dans ce fichier.
    ACoder { tour: u32, sortie: PathBuf },
}

impl Reception {
    /// Attend la page, en disant où elle en est. Un arrêt, une panne ou son silence y mettent fin.
    fn attendre<T>(&self, suivi: &Suivi<'_>, mut pret: impl FnMut(&mut Cours) -> Option<T>) -> Result<T, Erreur> {
        loop {
            let (rendu, part) = {
                let mut etat = self.etat();
                suivi.continuer()?;
                let silence = etat.silence;
                let cours = etat.cours.as_mut().ok_or_else(plus_attendu)?;
                if let Some(panne) = cours.panne.clone() {
                    return Err(panne);
                }
                let (rendu, part) = (pret(cours), cours.part());
                if rendu.is_some() {
                    self.reveil.notify_all();
                } else if cours.vue.elapsed() > silence {
                    return Err(refus(CodeErreur::Interne, dit!("L'export s'est arrêté : la fenêtre de Régie n'a plus répondu. Recommence.")));
                } else {
                    drop(self.reveil.wait_timeout(etat, REGARD));
                }
                (rendu, part)
            };
            // Hors du verrou : qui l'entend peut rappeler Régie.
            suivi.avancer(part);
            if let Some(rendu) = rendu {
                return Ok(rendu);
            }
        }
    }

    pub(super) fn suite(&self, suivi: &Suivi<'_>) -> Result<Suite, Erreur> {
        self.attendre(suivi, |cours| match cours.arrivage {
            Some(Arrivage::Images(_)) => Some(Suite::ACoder { tour: cours.tour, sortie: cours.chemin() }),
            Some(Arrivage::Fichier { .. }) if cours.fini => {
                cours.arrivage = None;
                Some(Suite::Fichier(cours.chemin()))
            }
            _ => None,
        })
    }

    /// L'image suivante ; vide après la dernière. `None` : la page a tout repris au début.
    pub(super) fn image(&self, tour: u32, suivi: &Suivi<'_>) -> Result<Option<Vec<u8>>, Erreur> {
        self.attendre(suivi, |cours| match &mut cours.arrivage {
            Some(Arrivage::Images(file)) if cours.tour == tour => {
                let image = file.pop_front().or_else(|| cours.fini.then(Vec::new));
                if image.is_some() {
                    cours.vue = Instant::now();
                }
                image.map(Some)
            }
            _ => Some(None),
        })
    }
}
