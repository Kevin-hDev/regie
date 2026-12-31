//! Les vignettes d'un plan : une image par seconde, rangées en une seule.
use super::{patience, Medias, COULEURS_JPEG};
use crate::programmes::{executer, Echec};
use regie_formats::Mesures;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub(crate) const RECETTE: &str = "bande 2";
pub(crate) const HAUTEUR: u32 = 96;
pub(crate) const COLONNES: u32 = 25;
const NOMBRE_MAX: u32 = 600;

/// Ce que la mosaïque montre : se calcule des mesures seules, rien à relire.
pub(crate) struct Grille {
    pub pas_s: f64,
    pub nombre: u32,
    pub largeur: u32,
}

pub(crate) fn grille(mesures: &Mesures) -> Grille {
    let pas_s = (mesures.duree_s / f64::from(NOMBRE_MAX)).max(1.0);
    let nombre = ((mesures.duree_s / pas_s).ceil() as u32).clamp(1, NOMBRE_MAX);
    let forme = mesures.largeur.zip(mesures.hauteur).map_or(1.0, |(l, h)| f64::from(l) / f64::from(h.max(1)));
    let largeur = (((f64::from(HAUTEUR) * forme / 2.0).round() as u32) * 2).clamp(2, 960);
    Grille { pas_s, nombre, largeur }
}

impl Medias {
    /// `round=up` compte les images comme [`grille`] ; `tpad` répète la dernière quand le son dure plus longtemps : sinon, des cases noires.
    /// `legere` : déjà redressée et en couleurs ordinaires, et bien plus vite lue que le départ.
    pub(crate) fn tirer_la_bande(&self, cle: &str, legere: &Path, mesures: &Mesures, arret: &AtomicBool) -> Result<PathBuf, Echec> {
        let Grille { pas_s, nombre, largeur } = grille(mesures);
        let filtre = format!("fps=1/{pas_s}:start_time=0:round=up,tpad=stop=-1:stop_mode=clone,scale={largeur}:{HAUTEUR}:{COULEURS_JPEG},setsar=1,format=yuvj420p,tile={COLONNES}x{}", nombre.div_ceil(COLONNES));
        self.copies.fabriquer(cle, "jpg", |sortie| {
            let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
            commande.arg("-i").arg(legere).args(["-frames:v", "1", "-vf", &filtre, "-q:v", "4", "-f", "mjpeg"]).arg(sortie);
            executer(commande, patience(mesures.duree_s), arret, |_| {})?;
            if sortie.metadata()?.len() > 0 { Ok(()) } else { Err(Echec::Refuse) }
        })
    }
}
