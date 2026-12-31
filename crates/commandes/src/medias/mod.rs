//! Les vidéos vues de près : adresses, mesures, affiches, copies de lecture. Jamais sous le verrou de l'état.
mod affiche;
pub(crate) mod bande;
pub(crate) mod analyse;
mod connues;
mod contenu;
mod figes;
mod file;
mod jetons;
mod lecture;
pub(crate) mod legere;
mod lot;
mod mesurer;
mod onde;
mod planche;
mod regards;
mod veille;
mod vignette;
pub(crate) mod wav;

pub(crate) use affiche::COULEURS_JPEG;
pub(crate) use analyse::{a_une_image, Analyse};
pub(crate) use contenu::{empreinte_lue, empreinte_retenue, retenir_empreinte};
pub(crate) use jetons::hasard;
pub(crate) use lecture::{filtre, preparer, Avance, illisible};
pub(crate) use mesurer::{couleurs_ordinaires, duree_des_pistes, mesurer, taille_vue, pcm_par_s, sonde, Sonde};
pub(crate) use onde::onde;
pub(crate) use vignette::{de_la_famille_mp4, lecteur, Image, POINTS_MAX};

use crate::annonces::Annonces;
use crate::cache::{cle, Cache, COPIES_GARDEES, COPIES_OCTETS, HEURE};
use crate::sources::{dans_le_nuage, Trace};
use crate::travaux::Travaux;
use crate::Programmes;
use connues::Connues;
use file::File;
use jetons::Jetons;
use regards::Regards;
use regie_formats::{Evenement, Id, Mesures};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use veille::Veille;
use vignette::Vignettes;

pub(crate) struct Medias {
    jetons: Jetons,
    pub cache: Cache,
    /// Celles des montages, à part : bien plus lourdes, et gardées plus longtemps.
    pub copies: Cache,
    pub programmes: Programmes,
    pub(crate) travaux: Arc<Travaux>,
    annonces: Arc<Annonces>,
    memoire: Mutex<Memoire>,
    vignettes: Mutex<Vignettes>,
    reveil: Condvar,
    /// Une onde à la fois. Pris seulement dans un travail, que la fermeture arrête.
    onde: Mutex<()>,
}

/// Tenu très peu de temps : jamais pendant qu'un programme tourne ou qu'un fichier se lit.
struct Memoire {
    connues: Connues,
    file: File,
    regards: Regards,
    veille: Veille,
}

/// Dix fois la durée d'un média : un vieil ordinateur arrive à le lire, un programme bloqué n'y reste pas. Huit heures au plus.
/// Les octets d'une vidéo refaite à un bit par point et par image, son AAC compris : au-dessus de ce qu'on écrit d'ordinaire.
pub(crate) fn poids_video(points: f64, mesures: &regie_formats::Mesures) -> u64 {
    ((points * mesures.images_par_s.unwrap_or(30.0) / 8.0 + SON_PAR_S) * mesures.duree_s) as u64
}

/// De l'AAC à 192 kbit/s.
pub(crate) const SON_PAR_S: f64 = 24_000.0;

pub(crate) fn patience(duree_s: f64) -> Duration {
    Duration::from_secs_f64((600.0 + 10.0 * duree_s.max(0.0)).min(8.0 * 3600.0))
}

/// Un fichier dont un écran veut tout savoir.
pub(crate) struct Demande {
    /// Réel : liens résolus.
    pub chemin: PathBuf,
    pub trace: Trace,
    /// `None` : un son des dossiers reliés, qui n'est d'aucune vidéo.
    pub video: Option<Id>,
    /// Vrai s'il faut en tirer une image, faute de couverture.
    pub affiche: bool,
}

#[derive(Default)]
pub(crate) struct Connu {
    pub en_ecriture: bool,
    pub mesures: Option<Mesures>,
    pub affiche: Option<String>,
}

impl Medias {
    /// `donnees` : le dossier de l'appli, déjà créé.
    pub(crate) fn new(donnees: &Path, programmes: Programmes, travaux: Arc<Travaux>, annonces: Arc<Annonces>, cache_octets: u64) -> Self {
        // Une adresse ne vaut que pour un chemin réel : celui du cache doit l'être aussi.
        let donnees = dunce::canonicalize(donnees).unwrap_or_else(|_| donnees.to_owned());
        let cache = Cache::new(donnees.join("cache"), cache_octets, HEURE);
        let copies = Cache::new(donnees.join("copies"), COPIES_OCTETS, COPIES_GARDEES);
        cache.menage();
        copies.menage();
        let memoire = Memoire { connues: Connues::lire(donnees.join("mesures.json")), file: File::default(), regards: Regards::default(), veille: Veille::default() };
        Self { jetons: Jetons::default(), cache, copies, programmes, travaux, annonces, memoire: Mutex::new(memoire), vignettes: Mutex::default(), reveil: Condvar::new(), onde: Mutex::default() }
    }

    pub(crate) fn annoncer(&self, evenement: Evenement) {
        self.annonces.dire(evenement);
    }

    fn memoire(&self) -> MutexGuard<'_, Memoire> {
        self.memoire.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `chemin` : réel, dans le cache ou les copies.
    pub(crate) fn adresse(&self, chemin: PathBuf) -> String {
        self.jetons.adresse(chemin, None).0
    }

    /// `chemin` : réel, dans une source ou dans la bibliothèque. `ailleurs` : ce que d'autres écrans doivent relire s'il a été
    /// refait sous le même nom, car leur ancienne adresse n'ouvre plus. Jamais sous un verrou.
    pub(crate) fn adresse_de(&self, chemin: PathBuf, trace: Trace, ailleurs: Option<Evenement>) -> String {
        let (adresse, refait) = self.jetons.adresse(chemin, Some(trace));
        if let Some(evenement) = ailleurs.filter(|_| refait) {
            self.annonces.dire(evenement);
        }
        adresse
    }

    /// Toutes : les écrans en redemandent de neuves avec leurs vidéos.
    pub(crate) fn oublier_les_adresses(&self) {
        self.jetons.vider();
    }

    /// Le fichier derrière une adresse, s'il est encore là et si c'est toujours lui.
    pub(crate) fn fichier(&self, adresse: &str) -> Option<PathBuf> {
        let chemin = self.jetons.chemin(adresse)?;
        // Remplacé depuis par un lien, il mènerait ailleurs ; reparti en ligne, le lire le téléchargerait.
        let sur = chemin.symlink_metadata().is_ok_and(|m| m.is_file() && !dans_le_nuage(&m)) && dunce::canonicalize(&chemin).is_ok_and(|reel| reel == chemin);
        if !sur {
            return None;
        }
        self.cache.servi(&chemin);
        self.copies.servi(&chemin);
        Some(chemin)
    }

    /// Ce qu'on sait déjà, dans le même ordre, sans rien attendre. Ce qui manque part se mesurer et sera annoncé.
    pub(crate) fn connaitre(self: &Arc<Self>, demandes: Vec<Demande>) -> Vec<Connu> {
        let affiches: Vec<Option<PathBuf>> = demandes.iter().map(|d| if d.affiche { self.cache.trouver(&cle(affiche::RECETTE, &d.chemin, d.trace.octets, d.trace.modifie), "jpg") } else { None }).collect();
        let mut memoire = self.memoire();
        let mut rendus = Vec::with_capacity(demandes.len());
        for (demande, affiche) in demandes.into_iter().zip(affiches) {
            let connue = memoire.connues.trouver(&cle(connues::RECETTE, &demande.chemin, demande.trace.octets, demande.trace.modifie)).cloned();
            let a_tirer = |c: &connues::Connue| demande.affiche && affiche.is_none() && c.a_une_image() && !c.sans_affiche && self.programmes.ffmpeg.is_some();
            let complet = connue.as_ref().is_some_and(|c| !a_tirer(c));
            let surveille = memoire.regards.etat(&demande.chemin, demande.trace);
            rendus.push(Connu { en_ecriture: surveille == Some(true), mesures: connue.and_then(|c| c.mesures), affiche: affiche.map(|a| self.adresse(a)) });
            if !complet && surveille.is_none() && self.programmes.ffprobe.is_some() {
                memoire.file.demander(demande);
            }
        }
        drop(memoire);
        self.lancer_le_lot();
        rendus
    }

    /// Après un lot que l'utilisateur a arrêté, rien ne se mesure plus tant qu'il ne relit pas ses dossiers.
    pub(crate) fn reprendre(&self) {
        self.memoire().file.en_pause = false;
        self.reprendre_les_vignettes();
    }

    /// Les travaux sont déjà arrêtés ; il reste la veille.
    pub(crate) fn fermer(&self, echeance: Instant) {
        let mut memoire = self.memoire();
        memoire.veille.fermee = true;
        self.reveil.notify_all();
        while memoire.veille.active {
            let reste = echeance.saturating_duration_since(Instant::now());
            if reste.is_zero() {
                return;
            }
            memoire = self.reveil.wait_timeout(memoire, reste).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}
