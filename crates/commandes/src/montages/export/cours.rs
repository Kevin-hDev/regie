//! Un export pendant que la page dessine : ce qu'elle doit faire, ce qui est reçu, et où cela s'écrit.
use regie_formats::{Erreur, ExportEnCours, Id};
use std::collections::VecDeque;
use std::fs::File;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Ce que dessiner fait de tout le travail.
pub(super) const DESSIN: (f64, f64) = (0.05, 0.85);

pub(super) struct Etat {
    pub cours: Option<Cours>,
    pub silence: Duration,
}

pub(super) struct Cours {
    pub travail: Id,
    pub a_dessiner: ExportEnCours,
    pub dossier: PathBuf,
    pub octets_max: u64,
    /// Le dernier signe de la page.
    pub vue: Instant,
    /// Combien de fois la page a commencé : rechargée, elle repart de la première image, dans un fichier neuf.
    pub tour: u32,
    pub images: u32,
    /// `None` tant que la page n'a pas commencé, et une fois qu'elle a fini.
    pub arrivage: Option<Arrivage>,
    pub fini: bool,
    pub panne: Option<Erreur>,
}

pub(super) enum Arrivage {
    /// Un MP4 déjà codé, par morceaux. `fin` : tout ce qui est avant est écrit.
    Fichier { fichier: File, fin: u64 },
    /// Des images entières, que FFmpeg code.
    Images(VecDeque<Vec<u8>>),
}

impl Cours {
    pub(super) fn chemin(&self) -> PathBuf {
        self.dossier.join(format!("image-{}.mp4", self.tour))
    }

    /// Le travail s'arrête avec la vraie cause ; qui envoyait la reçoit aussi.
    pub(super) fn echouer(&mut self, panne: Erreur) -> Erreur {
        self.panne = Some(panne.clone());
        panne
    }

    pub(super) fn part(&self) -> f64 {
        DESSIN.0 + (DESSIN.1 - DESSIN.0) * f64::from(self.images) / f64::from(self.a_dessiner.images)
    }

    pub(super) fn octets_d_une_image(&self) -> usize {
        self.a_dessiner.largeur as usize * self.a_dessiner.hauteur as usize * 3 / 2
    }
}

impl Etat {
    pub(super) fn attendu(&mut self, travail: &str) -> Option<&mut Cours> {
        self.cours.as_mut().filter(|c| c.travail.as_str() == travail && !c.fini && c.panne.is_none())
    }
}
