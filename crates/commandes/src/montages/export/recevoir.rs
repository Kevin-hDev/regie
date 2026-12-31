//! Les images d'un export, reçues de la page. Elle donne un travail, une place et un rang, jamais un chemin : c'est Régie qui sait
//! où écrire. Un seul export à la fois.
use super::cours::{Arrivage, Cours, Etat};
use super::{deja_en_cours, pas_dessinee};
use crate::ecriture::{pas, retirer_temporaire};
use crate::erreurs::{disque, refus};
use regie_formats::bornes::ENVOI_OCTETS;
use regie_formats::{CodeErreur, Erreur, ExportEnCours, Id};
use regie_langues::dit;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// La page donne signe de vie bien plus souvent, même quand elle dessine sans rien envoyer.
const SILENCE: Duration = Duration::from_secs(60);
/// Une image 4K pèse douze Mo : celle que FFmpeg va prendre, et la suivante.
const IMAGES_EN_FILE: usize = 2;

pub(crate) struct Reception {
    etat: Mutex<Etat>,
    pub(super) reveil: Condvar,
    pris: AtomicBool,
}

/// L'export en cours. Lâché, un autre peut partir.
pub(super) struct Prise(pub Arc<Reception>);

impl Drop for Prise {
    fn drop(&mut self) {
        self.0.pris.store(false, Ordering::Release);
    }
}

/// Tant qu'elle est tenue, la page peut envoyer.
pub(super) struct Seance<'r>(&'r Reception);

impl Drop for Seance<'_> {
    fn drop(&mut self) {
        self.0.etat().cours = None;
        self.0.reveil.notify_all();
    }
}

pub(super) fn plus_attendu() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Ce travail est déjà terminé."))
}

fn hors_bornes() -> Erreur {
    refus(CodeErreur::HorsLimites, dit!("Ce morceau de vidéo n'est pas celui que Régie attend."))
}

/// Le statut HTTP d'un morceau : le même dans la fenêtre et au banc.
pub fn statut_de_l_envoi(recu: &Result<(), Erreur>) -> u16 {
    match recu.as_ref().map_err(|e| e.code) {
        Ok(()) => 204,
        Err(CodeErreur::Introuvable) => 404,
        Err(CodeErreur::HorsLimites) => 413,
        Err(_) => 500,
    }
}

impl Default for Reception {
    fn default() -> Self {
        Self { etat: Mutex::new(Etat { cours: None, silence: SILENCE }), reveil: Condvar::new(), pris: AtomicBool::new(false) }
    }
}

impl Reception {
    pub(super) fn etat(&self) -> MutexGuard<'_, Etat> {
        self.etat.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn prendre(self: &Arc<Self>) -> Result<Prise, Erreur> {
        if self.pris.swap(true, Ordering::Acquire) { Err(deja_en_cours()) } else { Ok(Prise(Arc::clone(self))) }
    }

    pub(super) fn ouvrir(&self, travail: Id, a_dessiner: ExportEnCours, dossier: PathBuf, octets_max: u64) -> Seance<'_> {
        self.etat().cours = Some(Cours { travail, a_dessiner, dossier, octets_max, vue: Instant::now(), tour: 0, images: 0, arrivage: None, fini: false, panne: None });
        Seance(self)
    }

    /// `None` : cet export n'attend pas d'images. Ce qui était reçu repart de zéro.
    pub(super) fn commencer(&self, travail: &Id, secours: bool) -> Result<Option<ExportEnCours>, Erreur> {
        let mut etat = self.etat();
        let Some(cours) = etat.attendu(travail.as_str()) else { return Ok(None) };
        cours.arrivage = None;
        retirer_temporaire(&cours.chemin());
        (cours.tour, cours.images, cours.vue) = (cours.tour + 1, 0, Instant::now());
        let arrivage = if secours { Ok(Arrivage::Images(VecDeque::new())) } else { File::create_new(cours.chemin()).map(|fichier| Arrivage::Fichier { fichier, fin: 0 }) };
        self.reveil.notify_all();
        match arrivage {
            Ok(arrivage) => cours.arrivage = Some(arrivage),
            Err(panne) => return Err(cours.echouer(disque(panne))),
        }
        Ok(Some(cours.a_dessiner.clone()))
    }

    /// Faux : cet export n'attend pas d'images. `entier` : la page dit avoir tout dessiné.
    pub(super) fn finir(&self, travail: &Id, images: u32, entier: bool) -> bool {
        let mut etat = self.etat();
        let Some(cours) = etat.attendu(travail.as_str()).filter(|c| c.arrivage.is_some()) else { return false };
        cours.fini = true;
        if !entier || images != cours.a_dessiner.images || (matches!(cours.arrivage, Some(Arrivage::Images(_))) && cours.images != images) {
            cours.echouer(refus(CodeErreur::Interne, pas_dessinee()));
        }
        self.reveil.notify_all();
        true
    }

    /// Un morceau du fichier, à sa place ; en secours, l'image de ce rang. `image` : ce que la page a déjà dessiné. Vide, il dit
    /// seulement qu'elle est là.
    pub(crate) fn recevoir(&self, travail: &str, place: u64, image: u32, octets: &[u8]) -> Result<(), Erreur> {
        let mut etat = self.etat();
        let cours = etat.attendu(travail).filter(|c| c.arrivage.is_some()).ok_or_else(plus_attendu)?;
        if image > cours.a_dessiner.images {
            return Err(hors_bornes());
        }
        cours.vue = Instant::now();
        let (octets_max, tour, entiere) = (cours.octets_max, cours.tour, cours.octets_d_une_image());
        if let Some(Arrivage::Fichier { fichier, fin }) = &mut cours.arrivage {
            // Jamais de trou : ce qui n'a pas été reçu ne se verrait qu'une fois la vidéo finie.
            let apres = place.checked_add(octets.len() as u64).filter(|apres| place <= *fin && *apres <= octets_max && octets.len() <= ENVOI_OCTETS).ok_or_else(hors_bornes)?;
            let ecrit = if octets.is_empty() { Ok(()) } else { pas().and_then(|()| fichier.seek(SeekFrom::Start(place))).and_then(|_| fichier.write_all(octets)) };
            if let Err(panne) = ecrit {
                self.reveil.notify_all();
                return Err(cours.echouer(disque(panne)));
            }
            (*fin, cours.images) = ((*fin).max(apres), cours.images.max(image));
            return Ok(());
        }
        if octets.is_empty() {
            return Ok(());
        }
        loop {
            let cours = etat.attendu(travail).filter(|c| c.tour == tour).ok_or_else(plus_attendu)?;
            if octets.len() != entiere || image != cours.images || image == cours.a_dessiner.images {
                return Err(hors_bornes());
            }
            let Some(Arrivage::Images(file)) = &mut cours.arrivage else { return Err(plus_attendu()) };
            if file.len() < IMAGES_EN_FILE {
                file.push_back(octets.to_vec());
                cours.images += 1;
                self.reveil.notify_all();
                return Ok(());
            }
            // La page attend la réponse : elle ne dessine pas plus vite que FFmpeg ne code.
            etat = self.reveil.wait(etat).unwrap_or_else(|e| e.into_inner());
        }
    }

    #[cfg(test)]
    pub(crate) fn silence_max(&self, silence: Duration) {
        self.etat().silence = silence;
    }
}
