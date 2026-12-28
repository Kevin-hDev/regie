//! Lancer FFmpeg sur un fichier, suivre son avancée, puis relire ce qu'il a écrit.
use crate::erreurs::{disque, refus};
use crate::pose::place::trop_gros;
use crate::medias::{duree_des_pistes, lecteur, mesurer, patience, taille_vue, Avance, POINTS_MAX};
use crate::programmes::{executer, Echec};
use crate::travaux::Suivi;
use crate::Programmes;
use regie_langues::dit;
use regie_formats::{CodeErreur, Erreur};
use std::path::Path;

pub(super) fn illisible() -> &'static str {
    dit!("Ce fichier ne se lit pas : il est abîmé, ou pas fini d'écrire.")
}
fn ne_se_relit_pas() -> &'static str {
    dit!("Le fichier fabriqué ne se relit pas. Recommence.")
}
/// Une seconde : l'AAC et le MP3 ajoutent quelques millièmes de silence aux bords.
const DUREE_PRES_S: f64 = 1.0;

/// Ce qu'on lit, ce qu'on écrit, et la durée qu'on doit retrouver (rien pour une image).
pub(super) struct Ouvrage<'o> {
    pub entree: &'o Path,
    pub arguments: &'o [String],
    pub sortie: &'o Path,
    pub duree_s: Option<f64>,
    /// Au-delà, FFmpeg s'arrête sans le dire : le fichier est coupé.
    pub octets_max: u64,
}

/// Les points d'une image ou d'une vidéo à refaire. Aucun : FFprobe n'ose pas dire la taille d'une image démesurée.
pub(super) fn verifier_les_points((large, haut): (u32, u32)) -> Result<(), Erreur> {
    let points = u64::from(large) * u64::from(haut);
    if points == 0 || points > POINTS_MAX {
        return Err(refus(CodeErreur::DemandeInvalide, &dit!("Cette image est trop grande pour être convertie ici : {} millions de points au plus.", POINTS_MAX / 1_000_000)));
    }
    Ok(())
}

pub(super) fn conduire(programmes: &Programmes, ouvrage: &Ouvrage<'_>, suivi: &Suivi<'_>) -> Result<(), Erreur> {
    let Ouvrage { entree, arguments, sortie, duree_s, octets_max } = *ouvrage;
    let mut commande = programmes.ffmpeg()?;
    commande.args(lecteur(entree)).args(["-nostats", "-stats_period", "1", "-progress", "pipe:1", "-i"]).arg(entree).args(arguments).args(["-fs", &octets_max.to_string()]).arg(sortie);
    let mut avance = Avance::default();
    executer(commande, patience(duree_s.unwrap_or(0.0)), suivi.arret, |morceau| {
        if let (Some(fait), Some(total)) = (avance.lire(morceau), duree_s) {
            suivi.avancer(fait / total);
        }
    })
    .map_err(|e| e.dire(illisible()))?;
    if sortie.metadata().map_err(disque)?.len() >= octets_max {
        return Err(trop_gros());
    }
    // Un fichier à moitié écrit réussit parfois sans se plaindre.
    let relu = match duree_s {
        Some(voulue) => mesurer(programmes, sortie, suivi.arret).and_then(|m| {
            if (m.duree_s - voulue).abs() <= DUREE_PRES_S {
                return Ok(());
            }
            // La durée voulue est celle du fichier entier : une seule de ses pistes peut être plus courte.
            let piste = duree_des_pistes(programmes, entree, m.codec_video.is_some(), suivi.arret)?;
            let juste = piste.is_some_and(|piste| piste - DUREE_PRES_S <= m.duree_s && m.duree_s <= voulue + DUREE_PRES_S);
            juste.then_some(()).ok_or(Echec::Refuse)
        }),
        None => taille_vue(programmes, sortie, suivi.arret).map(drop),
    };
    relu.map_err(|e| match e {
        Echec::Refuse => refus(CodeErreur::FichierIllisible, ne_se_relit_pas()),
        autre => autre.dire(ne_se_relit_pas()),
    })
}
