//! Alléger à une qualité choisie, et dire d'avance ce que ça pèsera au plus.
use regie_langues::dit;
use super::faire::{Recette, Source};
use crate::cibles::Choisi;
use crate::erreurs::refus;
use crate::medias::filtre;
use crate::pose::place::octets_max;
use regie_formats::{Allegement, CodeErreur, Erreur, Genre};

/// Points carrés et côtés pairs, comme H.264 et les lecteurs l'attendent.
pub(super) const CARRE: &str = "scale=w='trunc(iw*if(sar,sar,1)/2)*2':h='trunc(ih/2)*2',setsar=1";
/// Au-dessous de ce rapport, annoncer un gain serait mentir.
const GAIN_UTILE: f64 = 0.95;
const IMAGES_PAR_S: f64 = 30.0;
/// Ce que l'encodeur peut prendre d'avance sur son débit : sur un clip court, c'est ce qui dépasse.
const TAMPON_S: f64 = 1.0;
/// L'index du MP4, en bits par seconde, et son entête, en octets.
const CONTENEUR: f64 = 12_000.0;
const ENTETE: f64 = 4_000.0;

pub(super) struct Force {
    crf: u32,
    bits_par_point: f64,
    petit_cote: u32,
    pub son: u64,
}

pub(super) const LEGER: Force = Force { crf: 20, bits_par_point: 0.12, petit_cote: u32::MAX, son: 160_000 };
pub(super) const MOYEN: Force = Force { crf: 24, bits_par_point: 0.07, petit_cote: 1080, son: 128_000 };
pub(super) const FORT: Force = Force { crf: 28, bits_par_point: 0.04, petit_cote: 720, son: 96_000 };

/// La largeur et la hauteur d'arrivée : le petit côté ramené à `petit_cote`, jamais agrandi.
pub(super) fn arrivee((large, haut): (u32, u32), petit_cote: u32) -> (f64, f64) {
    let part = (f64::from(petit_cote) / f64::from(large.min(haut).max(1))).min(1.0);
    (f64::from(large) * part, f64::from(haut) * part)
}

/// `D` : les bits par seconde que l'image ne dépasse pas.
fn debit_image(source: &Source, force: &Force) -> Option<f64> {
    let (large, haut) = arrivee(source.vue?, force.petit_cote);
    Some(large * haut * source.mesures.images_par_s.unwrap_or(IMAGES_PAR_S) * force.bits_par_point)
}

fn plafond(source: &Source, force: &Force) -> u64 {
    let son = if source.mesures.codec_son.is_some() { force.son as f64 } else { 0.0 };
    let duree_s = source.mesures.duree_s;
    let image = debit_image(source, force).unwrap_or(0.0) * (duree_s + TAMPON_S);
    ((image + (son + CONTENEUR) * duree_s) / 8.0 + ENTETE) as u64
}

/// Le poids à annoncer pour un fichier de `octets` ; rien s'il n'y a pas grand-chose à y gagner.
pub(super) fn annonce(source: &Source, force: &Force, octets: u64) -> Option<u64> {
    Some(plafond(source, force)).filter(|p| (*p as f64) < octets as f64 * GAIN_UTILE)
}

pub(super) fn arguments(texte: &[&str]) -> Vec<String> {
    texte.iter().map(|a| (*a).to_owned()).collect()
}

/// L'image en H.264 et le son en AAC, dans un MP4. `image` : la qualité et le filtre ; `son` : la façon de l'écrire.
pub(super) fn en_mp4(image: &[&str], son: &[&str]) -> Vec<String> {
    let debut: &[&str] = &["-map", "0:V:0", "-map", "0:a:0?", "-c:v", "libx264", "-preset", "fast"];
    arguments(&[debut, image, son, &["-pix_fmt", "yuv420p", "-movflags", "+faststart", "-f", "mp4"]].concat())
}

/// Un son seul, en AAC.
pub(super) fn en_m4a(son: &[&str]) -> Vec<String> {
    arguments(&[&["-map", "0:a:0"], son, &["-movflags", "+faststart", "-f", "ipod"]].concat())
}

pub(super) fn filtre_de(petit_cote: u32) -> String {
    format!("{CARRE},{},setsar=1", filtre(petit_cote))
}

pub(super) fn recette(choisi: &Choisi, source: &Source, comment: Allegement) -> Result<Recette, Erreur> {
    let force = match comment {
        Allegement::Leger {} => &LEGER,
        Allegement::Moyen {} => &MOYEN,
        Allegement::Fort {} => &FORT,
        // La taille visée a sa propre recette.
        Allegement::Taille { .. } => return Err(refus(CodeErreur::Interne, dit!("Régie s'est trompée de réglage pour ce fichier. Recommence."))),
    };
    let son = force.son.to_string();
    let arguments = match (choisi.genre, debit_image(source, force)) {
        (Genre::Son, _) => en_m4a(&["-c:a", "aac", "-b:a", &son]),
        (_, Some(debit)) => {
            let (crf, max, tampon, vf) = (force.crf.to_string(), (debit as u64).to_string(), ((debit * TAMPON_S) as u64).to_string(), filtre_de(force.petit_cote));
            en_mp4(&["-crf", &crf, "-maxrate", &max, "-bufsize", &tampon, "-vf", &vf], &["-c:a", "aac", "-b:a", &son])
        }
        (_, None) => return Err(refus(CodeErreur::FichierIllisible, dit!("Cette vidéo n'a pas d'image."))),
    };
    let besoin = plafond(source, force);
    Ok(Recette { arguments, besoin, octets_max: octets_max(besoin) })
}
