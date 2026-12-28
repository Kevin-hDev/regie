//! Alléger jusqu'à une taille donnée : on calcule le débit, on essaie, on resserre.
use regie_langues::dit;
use super::alleger::{en_m4a, en_mp4, filtre_de};
use super::conduire::{conduire, Ouvrage};
use super::fabriquer::fabriquer;
use super::faire::{Contexte, Source};
use crate::cibles::Choisi;
use crate::erreurs::{disque, refus};
use crate::pose::place::octets_max;
use crate::travaux::Suivi;
use regie_formats::{CodeErreur, Erreur, Genre, Rangement};
use std::path::PathBuf;

/// Le conteneur et les à-coups de l'encodeur prennent le reste.
const PART_UTILE: f64 = 0.95;
const PART_DU_SON: f64 = 0.15;
const SON_MIN: f64 = 32_000.0;
const SON_MAX: f64 = 128_000.0;
/// Un son seul prend tout, sans dépasser ce que l'AAC sait utiliser.
const SON_SEUL_MAX: f64 = 320_000.0;
const IMAGE_MIN: f64 = 100_000.0;
const BITS_PAR_POINT_MIN: f64 = 0.045;
const PETITS_COTES: [u32; 4] = [1080, 720, 540, 360];
// ponytail: un seul passage par essai ; l'encodage à deux passages si trois essais ne suffisent pas.
const ESSAIS: u32 = 3;
const RESSERRER: f64 = 0.97;

fn part_du_son(total: f64, a_du_son: bool) -> f64 {
    if a_du_son { (total * PART_DU_SON).clamp(SON_MIN, SON_MAX) } else { 0.0 }
}

/// La plus petite taille qu'on sait viser, en octets.
pub(super) fn minimum(source: &Source) -> u64 {
    let debit = if source.vue.is_none() {
        SON_MIN
    } else if source.mesures.codec_son.is_none() {
        IMAGE_MIN
    } else {
        IMAGE_MIN + SON_MIN
    };
    (debit * source.mesures.duree_s / 8.0 / PART_UTILE).ceil() as u64
}

fn trop_petit(source: &Source) -> Erreur {
    // En dixièmes de Mo, arrondi au-dessus : la taille proposée doit marcher.
    let dixiemes = minimum(source).div_ceil(100_000);
    let (entiers, reste) = (dixiemes / 10, dixiemes % 10);
    let quoi = if source.vue.is_some() {
        dit!("Trop petit pour cette vidéo : il lui faut au moins {},{} Mo.", entiers, reste)
    } else {
        dit!("Trop petit pour ce son : il lui faut au moins {},{} Mo.", entiers, reste)
    };
    refus(CodeErreur::DemandeInvalide, &quoi)
}

/// Le petit côté le plus grand qui laisse assez de bits à chaque point.
fn petit_cote(source: &Source, debit: f64) -> u32 {
    let Some((large, haut)) = source.vue else { return u32::MAX };
    let actuel = large.min(haut).max(1);
    let images = source.mesures.images_par_s.unwrap_or(30.0);
    let assez = |cote: &u32| {
        let part = f64::from(*cote) / f64::from(actuel);
        debit / (f64::from(large) * f64::from(haut) * part * part * images) >= BITS_PAR_POINT_MIN
    };
    let choix = std::iter::once(actuel).chain(PETITS_COTES.into_iter().filter(|c| *c < actuel));
    choix.clone().find(assez).or_else(|| choix.last()).unwrap_or(actuel)
}

fn recette(choisi: &Choisi, source: &Source, total: f64) -> Vec<String> {
    if choisi.genre == Genre::Son {
        let son = (total.clamp(SON_MIN, SON_SEUL_MAX) as u64).to_string();
        return en_m4a(&["-c:a", "aac", "-b:a", &son]);
    }
    let son = part_du_son(total, source.mesures.codec_son.is_some());
    let image = (total - son).max(IMAGE_MIN);
    let (debit, max, tampon) = ((image as u64).to_string(), ((image * 1.5) as u64).to_string(), ((image * 2.0) as u64).to_string());
    let (vf, son) = (filtre_de(petit_cote(source, image)), (son as u64).to_string());
    let son: &[&str] = if source.mesures.codec_son.is_some() { &["-c:a", "aac", "-b:a", &son] } else { &[] };
    en_mp4(&["-b:v", &debit, "-maxrate", &max, "-bufsize", &tampon, "-vf", &vf], son)
}

pub(super) fn alleger(contexte: &Contexte, choisi: &Choisi, source: &Source, nom: &str, vise: u64, suivi: &Suivi<'_>) -> Result<(PathBuf, Rangement), Erreur> {
    if choisi.trace.octets <= vise {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier fait déjà moins que ça.")));
    }
    if vise < minimum(source) {
        return Err(trop_petit(source));
    }
    fabriquer(contexte, choisi, nom, vise, |sortie| {
        let mut total = vise as f64 * 8.0 * PART_UTILE / source.mesures.duree_s;
        for _ in 0..ESSAIS {
            let voulu = recette(choisi, source, total);
            conduire(&contexte.medias.programmes, &Ouvrage { entree: &choisi.chemin, arguments: &voulu, sortie, duree_s: Some(source.mesures.duree_s), octets_max: octets_max(vise) }, suivi)?;
            let pese = sortie.metadata().map_err(disque)?.len();
            if pese <= vise {
                return Ok(());
            }
            total *= vise as f64 / pese as f64 * RESSERRER;
        }
        Err(refus(CodeErreur::DemandeInvalide, dit!("Régie n'est pas descendue à cette taille. Vise un peu plus haut.")))
    })
}
