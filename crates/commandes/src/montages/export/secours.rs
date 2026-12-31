//! Le secours : la page ne sait pas coder ses images, elle les envoie entières et FFmpeg les code.
use super::pas_dessinee;
use super::recevoir::Reception;
use crate::programmes::{executer_en_flux, Echec};
use crate::travaux::Suivi;
use crate::Programmes;
use regie_formats::{Erreur, ExportEnCours};
use std::path::Path;
use std::time::Duration;

/// La page donne le rythme, et son silence se surveille ailleurs : il ne reste qu'à ne pas laisser FFmpeg derrière soi.
const DUREE_MAX: Duration = Duration::from_secs(24 * 3600);
/// Sans le filtre, FFmpeg croit d'autres couleurs que celles de la page et les change.
const COULEURS: &str = "setparams=range=limited:colorspace=bt709:color_primaries=bt709:color_trc=bt709,format=yuv420p";

/// Faux : la page a tout repris au début, ce fichier ne sert plus.
pub(super) fn coder(programmes: &Programmes, reception: &Reception, a_dessiner: &ExportEnCours, tour: u32, sortie: &Path, suivi: &Suivi<'_>) -> Result<bool, Erreur> {
    let ExportEnCours { largeur, hauteur, images_par_s, .. } = a_dessiner;
    let mut commande = programmes.ffmpeg()?;
    // La liste posée devant toute entrée ne laisse passer que des fichiers reconnus : des images brutes n'en sont pas.
    commande.args(["-format_whitelist", "rawvideo", "-f", "rawvideo", "-pix_fmt", "nv12", "-s", &format!("{largeur}x{hauteur}"), "-framerate", &images_par_s.to_string()]);
    commande.args(["-color_range", "tv", "-i", "pipe:0", "-vf", COULEURS, "-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-profile:v", "high", "-g", "60"]);
    commande.args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"]).arg(sortie);
    let mut fin = None;
    let mut remplir = |morceau: &mut Vec<u8>| match reception.image(tour, suivi) {
        Ok(Some(image)) => {
            *morceau = image;
            Ok(())
        }
        autre => {
            fin = Some(autre.map(|_| false));
            Err(Echec::Arrete)
        }
    };
    let code = executer_en_flux(commande, DUREE_MAX, suivi.arret, Some(&mut remplir), &mut |_| Ok(()));
    match fin {
        Some(fin) => fin,
        None => code.map(|_| true).map_err(|e| e.dire(pas_dessinee())),
    }
}
