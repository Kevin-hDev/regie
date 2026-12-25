//! L'image qui représente une vidéo dans les listes, tirée d'elle.
use crate::cache::Cache;
use crate::programmes::{executer, Echec};
use crate::Programmes;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// À changer avec le filtre : les affiches déjà faites seront refaites.
pub(super) const RECETTE: &str = "affiche 1";
const DUREE_MAX: Duration = Duration::from_secs(60);
/// `dar` : la vraie forme à l'écran, quand les points de la vidéo ne sont pas carrés.
const FILTRE: &str = "scale=480:trunc(480/dar/2)*2,setsar=1,format=yuvj420p";

pub(super) fn tirer(cache: &Cache, programmes: &Programmes, cle: &str, chemin: &Path, duree_s: f64, arret: &AtomicBool) -> Result<PathBuf, Echec> {
    cache.fabriquer(cle, "jpg", |sortie| {
        // La piste d'images peut finir avant le son : FFmpeg réussit alors sans rien écrire. On reprend au début.
        for instant in [1.0_f64.min(duree_s / 2.0), 0.0] {
            let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
            commande.args(["-ss", &format!("{instant:.3}"), "-i"]).arg(chemin);
            commande.args(["-map", "0:V:0", "-frames:v", "1", "-vf", FILTRE, "-q:v", "4", "-f", "mjpeg"]).arg(sortie);
            executer(commande, DUREE_MAX, arret, |_| {})?;
            if sortie.metadata().is_ok_and(|m| m.len() > 0) {
                return Ok(());
            }
        }
        Err(Echec::Refuse)
    })
}
