//! L'image qui représente une vidéo dans les listes, tirée d'elle.
use super::{Image, Medias};
use crate::cache::{cle, Cache};
use crate::programmes::{executer, Echec};
use crate::reperes::empreinte;
use crate::sources::Trace;
use crate::Programmes;
use regie_formats::{Genre, Id};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// À changer avec le filtre : les affiches déjà faites seront refaites.
pub(super) const RECETTE: &str = "affiche 2";
const DUREE_MAX: Duration = Duration::from_secs(60);
/// Un JPEG ne dit pas avec quelles couleurs l'écrire : tout le monde le lit avec celles-ci, une vidéo en a souvent d'autres.
pub(crate) const COULEURS_JPEG: &str = "out_color_matrix=bt601:out_range=full";

pub(super) fn tirer(cache: &Cache, programmes: &Programmes, cle: &str, chemin: &Path, duree_s: f64, arret: &AtomicBool) -> Result<PathBuf, Echec> {
    // `dar` : la vraie forme à l'écran, quand les points de la vidéo ne sont pas carrés.
    let filtre = format!("scale=480:trunc(480/dar/2)*2:{COULEURS_JPEG},setsar=1,format=yuvj420p");
    cache.fabriquer(cle, "jpg", |sortie| {
        // La piste d'images peut finir avant le son : FFmpeg réussit alors sans rien écrire. On reprend au début.
        for instant in [1.0_f64.min(duree_s / 2.0), 0.0] {
            let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
            commande.args(["-ss", &format!("{instant:.3}"), "-i"]).arg(chemin);
            commande.args(["-map", "0:V:0", "-frames:v", "1", "-vf", &filtre, "-q:v", "4", "-f", "mjpeg"]).arg(sortie);
            executer(commande, DUREE_MAX, arret, |_| {})?;
            if sortie.metadata().is_ok_and(|m| m.len() > 0) {
                return Ok(());
            }
        }
        Err(Echec::Refuse)
    })
}

impl Medias {
    /// L'adresse de l'image qui représente un fichier qu'on examine : tirée d'une vidéo, réduite d'une image.
    pub(crate) fn affiche_de(&self, chemin: &Path, trace: Trace, genre: Genre, duree_s: f64, arret: &AtomicBool) -> Result<String, Echec> {
        let tiree = if genre == Genre::Image {
            // Son nom n'est que celui de ce contenu : un identifiant ne prend ni accent ni barre.
            let id = Id::try_from(empreinte(chemin.as_os_str().as_encoded_bytes())[..40].to_owned()).map_err(|_| Echec::Refuse)?;
            self.tirer_vignette(&Image { id, chemin: chemin.to_owned(), trace }, arret)?
        } else {
            tirer(&self.cache, &self.programmes, &cle(RECETTE, chemin, trace.octets, trace.modifie), chemin, duree_s, arret)?
        };
        Ok(self.adresse(tiree))
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::essais::plateau::FFMPEG;
    use std::process::Command;

    #[test]
    fn l_affiche_a_les_couleurs_de_la_video() {
        let dossier = tempfile::tempdir().unwrap();
        let film = dossier.path().join("film.mp4");
        let fait = Command::new(FFMPEG).args(["-v", "error", "-f", "lavfi", "-i", "color=c=0xC83214:s=320x240:d=0.2,format=gbrp,scale=out_color_matrix=bt709:out_range=limited,format=yuv420p"]).args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-c:v", "libx264", "-qp", "4"]).arg(&film).status().unwrap();
        assert!(fait.success());
        let programmes = Programmes { ffmpeg: Some(FFMPEG.into()), ffprobe: None, ..Default::default() };
        let affiche = tirer(&Cache::new(dossier.path().join("cache"), 1 << 20, crate::cache::HEURE), &programmes, "une", &film, 0.2, &AtomicBool::new(false)).unwrap();
        let point = Command::new(FFMPEG).args(["-v", "error", "-i"]).arg(affiche).args(["-vf", "scale=1:1", "-pix_fmt", "rgb24", "-f", "rawvideo", "pipe:1"]).output().unwrap().stdout;
        assert!(point.len() == 3 && point.iter().zip([200_u8, 50, 20]).all(|(lu, voulu)| lu.abs_diff(voulu) <= 6), "{point:?}");
    }
}
