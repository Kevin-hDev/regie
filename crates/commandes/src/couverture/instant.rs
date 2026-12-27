//! L'image qu'on voit à un instant : la dernière qui a commencé, même si la suivante se fait attendre.
use regie_langues::dit;
use super::{rendre, COTE_MAX, DUREE_MAX, POINTS_MAX};
use crate::medias::COULEURS_JPEG;
use crate::programmes::{executer_en_flux, par_ligne, Echec};
use crate::Programmes;
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// Avant l'instant demandé : assez pour trouver son image dans une vidéo ordinaire sans la parcourir.
const RECUL_S: f64 = 5.0;
/// Les dates d'un fichier sont arrondies.
const ARRONDI_S: f64 = 0.0005;
/// Plus que ce qui sépare deux images entières dans un fichier de caméra.
const ELAN_S: f64 = 10.0;

pub(super) fn tirer(programmes: &Programmes, video: &Path, instant_s: f64, arret: &AtomicBool) -> Result<Vec<u8>, Echec> {
    // Certaines caméras ne comptent pas depuis zéro ; l'écran et `-ss`, si.
    let (mut zero, mut sans_index) = (0.0, false);
    demander(programmes, video, &["-show_entries", "format=format_name,start_time"], arret, |nom, dit| {
        match nom {
            "start_time" => zero = dit.parse().unwrap_or(0.0),
            _ => sans_index = dit.starts_with("mpeg"),
        }
        true
    })?;
    let instant = zero + instant_s + ARRONDI_S;
    // Une image fixe de plus de cinq secondes, ou un son plus long que l'image : on repart du début.
    let mut trouvee: Option<f64> = None;
    for de in [(instant_s - RECUL_S).max(0.0), 0.0] {
        if trouvee.is_none() {
            let depuis = format!("{:.3}%", zero + de);
            demander(programmes, video, &["-select_streams", "V:0", "-read_intervals", &depuis, "-show_entries", "packet=pts_time,dts_time"], arret, |nom, dit| {
                let date = dit.parse::<f64>().ok();
                if nom == "pts_time" {
                    trouvee = trouvee.into_iter().chain(date.filter(|date| *date <= instant)).reduce(f64::max);
                }
                // Les images sont rangées dans l'ordre où elles se décodent, pas où elles se montrent. Une image ne se
                // montre jamais avant d'être décodée : passé l'instant, aucune de celles qui suivent ne peut plus convenir.
                nom != "dts_time" || date.is_none_or(|date| date <= instant)
            })?;
        }
    }
    // Sans index, FFmpeg se place entre deux images entières et n'a pas de quoi décoder la nôtre : il lui faut de l'élan.
    // S'il se place après elle, elle manque à l'appel, et on repart du début du fichier.
    let place_s = trouvee.unwrap_or(zero) - zero - if sans_index { ELAN_S } else { ARRONDI_S };
    if place_s > 0.0 {
        match une_image(programmes, video, Some(place_s), trouvee, arret) {
            Err(Echec::Refuse) => {}
            rendu => return rendu,
        }
    }
    une_image(programmes, video, None, trouvee, arret)
}

/// L'image datée de `date`, et elle seule ; sans date, la première. `place_s` : où commencer à décoder.
fn une_image(programmes: &Programmes, video: &Path, place_s: Option<f64>, date: Option<f64>, arret: &AtomicBool) -> Result<Vec<u8>, Echec> {
    let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
    // Les dates du fichier, les mêmes que pour FFprobe. Sinon FFmpeg compte depuis la première image, même quand le son part avant elle.
    commande.args(["-copyts", "-max_pixels", &POINTS_MAX.to_string()]);
    if let Some(place_s) = place_s {
        commande.args(["-ss", &format!("{place_s:.6}")]);
    }
    commande.arg("-i").arg(video).args(["-map", "0:V:0", "-fps_mode", "passthrough"]);
    let elle_seule = date.map(|date| format!("trim={:.6}:{:.6},", date - ARRONDI_S, date + ARRONDI_S)).unwrap_or_default();
    // `dar` : la vraie forme à l'écran, quand les points de la vidéo ne sont pas carrés.
    let taille = dit!("min(1,{COTE_MAX}/max(ih*dar,ih))");
    commande.args(["-vf", &format!("{elle_seule}scale=w='round(ih*dar*{taille})':h='round(ih*{taille})':{COULEURS_JPEG},setsar=1,format=yuvj420p")]);
    rendre(commande, arret)
}

/// Chaque valeur que rend FFprobe, avec son nom, tant que `recevoir` en veut.
fn demander(programmes: &Programmes, video: &Path, demande: &[&str], arret: &AtomicBool, mut recevoir: impl FnMut(&str, &str) -> bool) -> Result<(), Echec> {
    let mut commande = programmes.ffprobe().map_err(|_| Echec::Absent)?;
    commande.args(demande).args(["-of", "default=nw=1", "-i"]).arg(video);
    let mut assez = false;
    let rendu = executer_en_flux(commande, DUREE_MAX, arret, None, &mut par_ligne(|ligne| {
        assez = ligne.trim().split_once('=').is_some_and(|(nom, dit)| !recevoir(nom, dit));
        if assez { Err(Echec::Refuse) } else { Ok(()) }
    }));
    if assez { Ok(()) } else { rendu.map(|_| ()) }
}
