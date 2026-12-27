//! La couverture d'une vidéo, tirée d'un de ses instants ou d'une image. Rend un JPEG, sans rien écrire.
mod action;
mod entete;
mod instant;

pub(crate) use action::pour;

use regie_langues::dit;
use crate::erreurs::{fichier_introuvable, refus};
use crate::medias::{mesurer, COULEURS_JPEG, POINTS_MAX};
use crate::programmes::{executer, Echec};
use crate::sources::dans_le_nuage;
use crate::Programmes;
use entete::Entete;
use regie_formats::{CodeErreur, Erreur};
use std::fs::File;
use std::io::{BufReader, ErrorKind};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const COTE_MAX: f64 = 4096.0;
const COTE_PODCAST: u32 = 1080;
/// Un JPEG de 4 096 points de côté en fait dix fois moins.
const JPEG_OCTETS: usize = 64 * 1024 * 1024;
const IMAGE_OCTETS: u64 = 512 * 1024 * 1024;
const DUREE_MAX: Duration = Duration::from_secs(60);
fn illisible() -> &'static str {
    dit!("Ce fichier n'est pas une image JPEG, PNG ou WebP lisible.")
}

/// Chemins réels, liens résolus.
pub(crate) enum Depart<'d> {
    Instant(f64),
    Image(&'d Path),
}

pub(crate) fn fabriquer(programmes: &Programmes, video: &Path, depart: &Depart<'_>, arret: &AtomicBool) -> Result<Vec<u8>, Erreur> {
    present(video, dit!("Cette vidéo est restée en ligne. Télécharge-la sur cet ordinateur, puis recommence."))?;
    let mesures = mesurer(programmes, video, arret).map_err(|e| e.dire(dit!("Cette vidéo ne se lit pas : elle est abîmée, ou pas finie d'écrire. Vérifie-la dans un autre lecteur.")))?;
    match depart {
        Depart::Instant(instant_s) => {
            if mesures.codec_video.is_none() {
                return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce son n'a pas d'image. Choisis un fichier image pour sa couverture.")));
            }
            if !(0.0..=mesures.duree_s).contains(instant_s) {
                return Err(refus(CodeErreur::DemandeInvalide, dit!("Cet instant est après la fin de la vidéo. Choisis-en un avant.")));
            }
            instant::tirer(programmes, video, *instant_s, arret).map_err(|e| e.dire(dit!("Cette image de la vidéo ne se lit pas. Choisis un autre instant.")))
        }
        Depart::Image(image) => {
            present(image, dit!("Cette image est restée en ligne. Télécharge-la sur cet ordinateur, puis recommence."))?;
            let forme = match (mesures.codec_video, mesures.largeur, mesures.hauteur) {
                (Some(_), Some(largeur), Some(hauteur)) => reduite(largeur, hauteur),
                _ => (COTE_PODCAST, COTE_PODCAST),
            };
            d_une_image(programmes, image, forme, arret)
        }
    }
}

/// Largeur et hauteur, sans rien décoder. `None` : Régie ne connaît pas cette sorte d'image.
pub(crate) fn taille(image: &Path) -> Option<(u32, u32)> {
    let entete = entete::lire(&mut BufReader::new(File::open(image).ok()?)).ok()??;
    Some((entete.largeur, entete.hauteur))
}

fn present(chemin: &Path, en_ligne: &str) -> Result<(), Erreur> {
    match chemin.metadata() {
        Ok(infos) if infos.is_file() && dans_le_nuage(&infos) => Err(refus(CodeErreur::FichierIllisible, en_ligne)),
        Ok(infos) if infos.is_file() => Ok(()),
        _ => Err(fichier_introuvable()),
    }
}

/// À l'échelle, avec un point au moins de chaque côté.
fn a_l_echelle((largeur, hauteur): (u32, u32), echelle: f64) -> (u32, u32) {
    let cote = |points: u32| ((f64::from(points) * echelle).round() as u32).max(1);
    (cote(largeur), cote(hauteur))
}

fn reduite(largeur: u32, hauteur: u32) -> (u32, u32) {
    a_l_echelle((largeur, hauteur), (COTE_MAX / f64::from(largeur.max(hauteur))).min(1.0))
}

fn d_une_image(programmes: &Programmes, image: &Path, forme: (u32, u32), arret: &AtomicBool) -> Result<Vec<u8>, Erreur> {
    let pas_une_image = || refus(CodeErreur::FichierIllisible, illisible());
    let fichier = File::open(image).map_err(crate::erreurs::disque)?;
    if fichier.metadata().map_err(crate::erreurs::disque)?.len() > IMAGE_OCTETS {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Cette image est trop lourde : 512 Mo au plus.")));
    }
    // Sa taille se lit avant de la décoder : quelques octets suffisent à en annoncer une qui remplirait la mémoire.
    let entete = match entete::lire(&mut BufReader::new(fichier)) {
        Ok(Some(entete)) => entete,
        Err(panne) if panne.kind() != ErrorKind::UnexpectedEof => return Err(crate::erreurs::disque(panne)),
        _ => return Err(pas_une_image()),
    };
    if u64::from(entete.largeur) * u64::from(entete.hauteur) > POINTS_MAX {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Cette image a trop de points : 60 millions au plus.")));
    }
    composer(programmes, image, &entete, forme, arret).map_err(|e| e.dire(illisible()))
}

fn composer(programmes: &Programmes, image: &Path, entete: &Entete, forme: (u32, u32), arret: &AtomicBool) -> Result<Vec<u8>, Echec> {
    let droite = if couchee(programmes, image, entete, arret)? { (entete.hauteur, entete.largeur) } else { (entete.largeur, entete.hauteur) };
    let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
    commande.args(["-f", entete.format.lecteur(), "-max_pixels", &POINTS_MAX.to_string(), "-i"]).arg(image);
    let filtres = filtres(droite, forme);
    // Un JPEG n'a pas de transparence ; les autres se posent sur du blanc, sinon elle sortirait noire.
    let sur_blanc = match entete.format {
        entete::Format::Jpeg => "[0:v]".to_owned(),
        _ => format!("color=white:s={}x{},format=gbrp[blanc];[blanc][0:v]overlay=format=gbrp[pleine];[pleine]", droite.0, droite.1),
    };
    commande.args(["-filter_complex", &format!("{sur_blanc}{filtres}[couverture]"), "-map", "[couverture]"]);
    rendre(commande, arret)
}

fn filtres(droite: (u32, u32), forme: (u32, u32)) -> String {
    let (largeur, hauteur) = forme;
    let echelle = (f64::from(largeur) / f64::from(droite.0)).min(f64::from(hauteur) / f64::from(droite.1));
    let ecart = |points: u32, voulus: u32| (f64::from(voulus) - f64::from(points) * echelle).abs();
    if ecart(droite.0, largeur) < 1.0 && ecart(droite.1, hauteur) < 1.0 {
        let (l, h) = if echelle < 1.0 { forme } else { droite };
        return format!("scale={l}:{h}:flags=lanczos:{COULEURS_JPEG},setsar=1,format=yuvj420p");
    }
    let (l, h) = a_l_echelle(droite, echelle);
    // Recadré avant d'être agrandi : dans l'autre ordre, une image tout en longueur passerait par une taille démesurée.
    let rapport = f64::from(largeur) / f64::from(hauteur);
    let garde = |points: u32, autant: f64| f64::from(points).min(autant.round()).max(1.0);
    let (cl, ch) = (garde(droite.0, f64::from(droite.1) * rapport), garde(droite.1, f64::from(droite.0) / rapport));
    let flou = largeur.max(hauteur) / 40 + 1;
    format!("split[a][b];[a]crop={cl}:{ch},scale={largeur}:{hauteur},gblur=sigma={flou}[fond];[b]scale={l}:{h}:flags=lanczos[nette];[fond][nette]overlay=(W-w)/2:(H-h)/2:format=gbrp,scale={COULEURS_JPEG},setsar=1,format=yuvj420p")
}

/// Prise téléphone debout : FFmpeg la redresse, et sa largeur devient sa hauteur.
fn couchee(programmes: &Programmes, image: &Path, entete: &Entete, arret: &AtomicBool) -> Result<bool, Echec> {
    let mut commande = programmes.ffprobe().map_err(|_| Echec::Absent)?;
    commande.args(["-f", entete.format.lecteur(), "-max_pixels", &POINTS_MAX.to_string(), "-read_intervals", "%+#1"]);
    commande.args(["-show_entries", "frame=width:frame_side_data=rotation", "-of", "default=nw=1", "-i"]).arg(image);
    let mut dit = Vec::new();
    executer(commande, DUREE_MAX, arret, |morceau| dit.extend_from_slice(&morceau[..morceau.len().min(4096_usize.saturating_sub(dit.len()))]))?;
    let dit = String::from_utf8_lossy(&dit);
    let nombre = |nom: &str| dit.lines().find_map(|ligne| ligne.strip_prefix(nom)?.parse::<f64>().ok());
    // Pas d'image du tout : FFprobe le dit sans échouer.
    nombre("width=").ok_or(Echec::Refuse)?;
    Ok((nombre("rotation=").unwrap_or(0.0) / 90.0).round() as i64 % 2 != 0)
}

/// `commande` : ses entrées et ses filtres. Rend l'image, écrite en JPEG.
fn rendre(mut commande: std::process::Command, arret: &AtomicBool) -> Result<Vec<u8>, Echec> {
    commande.args(["-frames:v", "1", "-map_metadata", "-1", "-c:v", "mjpeg", "-q:v", "2", "-f", "image2pipe", "pipe:1"]);
    let mut jpeg = Vec::new();
    crate::programmes::executer_en_flux(commande, DUREE_MAX, arret, None, &mut |morceau| {
        jpeg.extend_from_slice(morceau);
        if jpeg.len() > JPEG_OCTETS { Err(Echec::Refuse) } else { Ok(()) }
    })?;
    if jpeg.is_empty() { Err(Echec::Refuse) } else { Ok(jpeg) }
}
