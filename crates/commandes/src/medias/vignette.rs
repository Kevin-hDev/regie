//! L'image réduite d'un élément de la bibliothèque, transparence gardée. Celles qui manquent se tirent en un seul travail,
//! annoncé une seule fois.
use super::Medias;
use crate::cache::{cle, Cache};
use crate::programmes::{executer, Echec};
use crate::sources::Trace;
use crate::travaux::Suivi;
use regie_formats::bornes::ELEMENTS_MAX;
use regie_formats::{Erreur, Evenement, GenreTravail, Id};
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::Duration;

/// À changer avec le filtre : celles déjà faites seront refaites.
const RECETTE: &str = "vignette 1";
const DUREE_MAX: Duration = Duration::from_secs(60);
/// Au-delà, quelques octets bien choisis rempliraient la mémoire.
pub(crate) const POINTS_MAX: u64 = 60_000_000;
const FILTRE: &str = "scale=w='min(480,iw)':h='min(480,ih)':force_original_aspect_ratio=decrease,format=rgba";

pub(crate) struct Image {
    pub id: Id,
    /// Réel : liens résolus.
    pub chemin: PathBuf,
    pub trace: Trace,
}

impl Image {
    /// Par son contenu : tirée à l'ajout depuis la copie, elle sert encore quand celle-ci a pris son nom.
    fn cle(&self) -> String {
        cle(RECETTE, Path::new(self.id.as_str()), self.trace.octets, self.trace.modifie)
    }
}

/// HEIC et AVIF. Un téléphone y découpe sa photo en carreaux, chacun une piste : la première piste n'en montre qu'un coin,
/// et FFmpeg range l'image entière dans un groupe.
pub(crate) fn de_la_famille_mp4(chemin: &Path) -> io::Result<bool> {
    let mut tete = Vec::new();
    File::open(chemin)?.take(8).read_to_end(&mut tete)?;
    Ok(tete.ends_with(b"ftyp"))
}

/// À poser avant le fichier. FFmpeg prend un JPEG, ou une image nommée « photo {1}.png », pour une série d'images, qu'il n'a pas
/// le droit d'ouvrir : on lui nomme le format. Un fichier qui ne s'ouvre pas, c'est FFmpeg qui le dira.
pub(crate) fn lecteur(chemin: &Path) -> &'static [&'static str] {
    let mut tete = Vec::new();
    if File::open(chemin).and_then(|f| f.take(21).read_to_end(&mut tete)).is_err() {
        return &[];
    }
    match tete.as_slice() {
        [0xff, 0xd8, 0xff, ..] => &["-f", "jpeg_pipe"],
        [0x89, b'P', b'N', b'G', ..] => &["-f", "png_pipe"],
        [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => &["-f", "tiff_pipe"],
        [b'B', b'M', ..] => &["-f", "bmp_pipe"],
        // Animée : l'autre lecteur n'en ouvre aucune.
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', b'V', b'P', b'8', b'X', _, _, _, _, drapeaux, ..] if drapeaux & 2 != 0 => &["-f", "webp_anim"],
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => &["-f", "webp_pipe"],
        _ => &[],
    }
}

#[derive(Default)]
pub(super) struct Vignettes {
    attendues: BTreeMap<String, Image>,
    /// FFmpeg ne sait pas les lire : les redemander à chaque affichage tournerait sans fin.
    ratees: HashSet<String>,
    en_route: bool,
    /// L'utilisateur a arrêté le travail.
    en_pause: bool,
}

/// Rend la file libre quoi qu'il arrive au travail, même refusé avant d'avoir commencé.
struct Lot {
    medias: Arc<Medias>,
    fini: bool,
}

impl Drop for Lot {
    fn drop(&mut self) {
        if !self.fini {
            let mut vignettes = self.medias.vignettes();
            vignettes.attendues.clear();
            vignettes.en_route = false;
        }
    }
}

impl Lot {
    fn mener(mut self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let (mut vues, mut faites) = (0, 0);
        while let Some((cle, image, reste)) = self.suivante() {
            suivi.continuer().inspect_err(|_| self.medias.vignettes().en_pause = true)?;
            match self.medias.tirer_vignette(&image, suivi.arret) {
                Ok(_) => faites += 1,
                Err(Echec::Refuse | Echec::TropLong) => self.medias.vignettes().rater(cle),
                // Un disque plein ou un arrêt ne dit rien de l'image : on réessaiera à la prochaine demande.
                Err(Echec::Arrete | Echec::Absent | Echec::Disque(_)) => {}
            }
            vues += 1;
            suivi.avancer(f64::from(vues) / f64::from(vues + reste));
        }
        if faites > 0 {
            self.medias.annonces.dire(Evenement::Bibliotheque);
        }
        Ok(())
    }

    /// Dans le même tour de verrou : une demande qui arrive ensuite ouvre un nouveau lot au lieu de tomber dans celui qui finit.
    fn suivante(&mut self) -> Option<(String, Image, u32)> {
        let mut vignettes = self.medias.vignettes();
        let suivante = vignettes.attendues.pop_first();
        let reste = vignettes.attendues.len() as u32;
        if suivante.is_none() {
            vignettes.en_route = false;
            drop(vignettes);
            self.fini = true;
        }
        suivante.map(|(cle, image)| (cle, image, reste))
    }
}

impl Vignettes {
    fn rater(&mut self, cle: String) {
        if self.ratees.len() >= 2 * ELEMENTS_MAX {
            self.ratees.clear();
        }
        self.ratees.insert(cle);
    }
}

impl Medias {
    fn vignettes(&self) -> MutexGuard<'_, Vignettes> {
        self.vignettes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn tirer_vignette(&self, image: &Image, arret: &AtomicBool) -> Result<PathBuf, Echec> {
        self.reduire_l_image(&self.cache, &image.cle(), image, "png", FILTRE, &["-c:v", "png"], arret)
    }

    /// Une image sous une autre forme, dans `cache`. `sortie_en` : le codec et ses réglages.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn reduire_l_image(&self, cache: &Cache, cle: &str, image: &Image, extension: &str, filtre: &str, sortie_en: &[&str], arret: &AtomicBool) -> Result<PathBuf, Echec> {
        let tirer = |entree: &str, sortie: &Path| {
            let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
            commande.args(lecteur(&image.chemin)).arg("-i").arg(&image.chemin);
            commande.args(["-filter_complex", &format!("[{entree}]{filtre}"), "-frames:v", "1"]).args(sortie_en).args(["-f", "image2pipe"]).arg(sortie);
            executer(commande, DUREE_MAX, arret, |_| {})?;
            if sortie.metadata().is_ok_and(|m| m.len() > 0) { Ok(()) } else { Err(Echec::Refuse) }
        };
        let assemblee = de_la_famille_mp4(&image.chemin)?;
        cache.fabriquer(cle, extension, |sortie| match assemblee.then(|| tirer("0:g:0", sortie)) {
            None | Some(Err(Echec::Refuse)) => tirer("0:v:0", sortie),
            Some(issue) => issue,
        })
    }

    /// Les adresses de celles qui sont prêtes, dans le même ordre, sans rien attendre. Les autres seront annoncées.
    pub(crate) fn connaitre_vignettes(self: &Arc<Self>, images: Vec<Image>) -> Vec<Option<String>> {
        let mut rendues = Vec::with_capacity(images.len());
        let mut manquantes = Vec::new();
        for image in images {
            let cle = image.cle();
            let prete = self.cache.trouver(&cle, "png");
            if prete.is_none() {
                manquantes.push((cle, image));
            }
            rendues.push(prete.map(|chemin| self.adresse(chemin)));
        }
        if self.programmes.ffmpeg.is_some() {
            self.demander(manquantes);
        }
        rendues
    }

    fn demander(self: &Arc<Self>, manquantes: Vec<(String, Image)>) {
        {
            let mut vignettes = self.vignettes();
            let place = ELEMENTS_MAX.saturating_sub(vignettes.attendues.len());
            let utiles: Vec<_> = manquantes.into_iter().filter(|(cle, _)| !vignettes.ratees.contains(cle)).take(place).collect();
            if vignettes.en_pause || utiles.is_empty() {
                return;
            }
            vignettes.attendues.extend(utiles);
            if std::mem::replace(&mut vignettes.en_route, true) {
                return;
            }
        }
        let lot = Lot { medias: Arc::clone(self), fini: false };
        // Refusé à la fermeture, ou si cent travaux attendent : `lot` est alors lâché, et la file avec lui.
        let _refuse = self.travaux.lancer(GenreTravail::Mesurer, None, None, |suivi| lot.mener(suivi).map(|()| None));
    }

    pub(crate) fn reprendre_les_vignettes(&self) {
        self.vignettes().en_pause = false;
    }

    #[cfg(test)]
    pub(crate) fn vignettes_en_pause(&self) {
        self.vignettes().en_pause = true;
    }
}
