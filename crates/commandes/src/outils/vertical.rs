//! Mettre une vidéo en 9:16 : des bandes, un fond flou, ou un recadrage.
use regie_langues::dit;
use super::alleger::{en_mp4, CARRE};
use super::faire::{Recette, Source};
use crate::cibles::Choisi;
use crate::erreurs::refus;
use crate::medias::poids_video;
use crate::pose::place::octets_max;
use regie_formats::bornes::{VERTICAL_HAUTEUR, VERTICAL_LARGEUR};
use regie_formats::{Cadrage, CodeErreur, Erreur};

const PRES_DU_VERTICAL: f64 = 0.01;

fn cadre(cadrage: Cadrage) -> String {
    let (l, h) = (VERTICAL_LARGEUR, VERTICAL_HAUTEUR);
    let dedans = format!("scale={l}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2");
    let dehors = "force_original_aspect_ratio=increase";
    match cadrage {
        Cadrage::Bandes {} => format!("{dedans},pad={l}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1"),
        // Le fond se floute en petit : plus vite, et ça ne se voit pas.
        Cadrage::Flou {} => format!("split[a][b];[a]scale={}:{}:{dehors},crop={}:{},gblur=sigma=12,scale={l}:{h}[fond];[b]{dedans}[devant];[fond][devant]overlay=(W-w)/2:(H-h)/2,setsar=1", l / 4, h / 4, l / 4, h / 4),
        // `x`, `y` : le point de l'image qu'on garde au milieu.
        Cadrage::Recadrer { x, y } => format!("scale={l}:{h}:{dehors}:force_divisible_by=2,crop={l}:{h}:x='clip({x:.4}*iw-{},0,iw-{l})':y='clip({y:.4}*ih-{},0,ih-{h})',setsar=1", l / 2, h / 2),
    }
}

pub(super) fn recette(choisi: &Choisi, source: &Source, cadrage: Cadrage) -> Result<Recette, Erreur> {
    let Some((large, haut)) = source.vue else { return Err(refus(CodeErreur::FichierIllisible, dit!("Cette vidéo n'a pas d'image."))) };
    let voulu = f64::from(VERTICAL_LARGEUR) / f64::from(VERTICAL_HAUTEUR);
    if (f64::from(large) / f64::from(haut) - voulu).abs() <= voulu * PRES_DU_VERTICAL {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Cette vidéo est déjà en vertical.")));
    }
    let son: &[&str] = if source.mesures.codec_son.as_deref() == Some("aac") { &["-c:a", "copy"] } else { &["-c:a", "aac", "-b:a", "192k"] };
    let vf = format!("{CARRE},{}", cadre(cadrage));
    let au_plus = poids_video(f64::from(VERTICAL_LARGEUR) * f64::from(VERTICAL_HAUTEUR), &source.mesures).max(choisi.trace.octets);
    Ok(Recette { arguments: en_mp4(&["-crf", "18", "-vf", &vf], son), besoin: choisi.trace.octets, octets_max: octets_max(au_plus) })
}
