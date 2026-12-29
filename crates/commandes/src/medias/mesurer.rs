//! Ce que FFprobe dit d'un fichier, traduit en ce que l'appli montre.
use super::{patience, Avance};
use crate::programmes::{executer, Echec};
use crate::Programmes;
use regie_formats::Mesures;
use serde::Deserialize;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const DUREE_MAX: Duration = Duration::from_secs(30);
const CHAMPS: &str = "format=start_time,duration,format_name:stream=codec_type,codec_name,channels,sample_rate,width,height,sample_aspect_ratio,pix_fmt,color_transfer,avg_frame_rate,r_frame_rate,duration:stream_disposition=attached_pic:stream_side_data=rotation:stream_tags=rotate,DURATION:stream_group";

#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct Sonde {
    format: Format,
    streams: Vec<Flux>,
    stream_groups: Vec<Groupe>,
}

/// Une photo de téléphone découpée en carreaux : chaque flux n'en est qu'un, le groupe dit la taille entière.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Groupe {
    r#type: String,
    components: Vec<Taille>,
    /// L'ordre de tourner la photo entière est rangé ici, pas sur ses carreaux.
    side_data_list: Vec<Donnee>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Taille {
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Format {
    start_time: Option<String>,
    duration: Option<String>,
    format_name: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Flux {
    codec_type: String,
    codec_name: Option<String>,
    channels: Option<u32>,
    sample_rate: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    sample_aspect_ratio: Option<String>,
    pix_fmt: Option<String>,
    color_transfer: Option<String>,
    avg_frame_rate: String,
    r_frame_rate: String,
    duration: Option<String>,
    disposition: Disposition,
    side_data_list: Vec<Donnee>,
    tags: Tags,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Disposition {
    attached_pic: u8,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Donnee {
    rotation: Option<f64>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Tags {
    rotate: Option<String>,
    /// La durée d'une piste Matroska : « 00:00:05.000000000 ».
    #[serde(rename = "DURATION")]
    duree: Option<String>,
}

fn positif(nombre: f64) -> Option<f64> {
    Some(nombre).filter(|n| n.is_finite() && *n > 0.0)
}

fn secondes(texte: &Option<String>) -> Option<f64> {
    positif(texte.as_deref()?.parse().ok()?)
}

/// « 30000/1001 » ; « 0/0 » quand FFprobe ne sait pas.
fn frequence(texte: &str) -> Option<f64> {
    let (haut, bas) = texte.split_once('/')?;
    positif(haut.parse::<f64>().ok()? / bas.parse::<f64>().ok()?)
}

impl Flux {
    /// Filmée téléphone debout : enregistrée couchée, avec l'ordre de la tourner.
    fn couchee(&self) -> bool {
        quart(angle(&self.side_data_list).or_else(|| self.tags.rotate.as_ref()?.parse().ok()).unwrap_or(0.0))
    }
}

fn angle(donnees: &[Donnee]) -> Option<f64> {
    donnees.iter().find_map(|d| d.rotation)
}

/// Un quart de tour, ou trois : la largeur et la hauteur s'échangent.
fn quart(angle: f64) -> bool {
    (angle / 90.0).round() as i64 % 2 != 0
}

/// « heures:minutes:secondes ».
fn horloge(texte: &str) -> Option<f64> {
    positif(texte.split(':').try_fold(0.0, |total, part| Some(total * 60.0 + part.parse::<f64>().ok()?))?)
}

fn image_de(flux: &[Flux]) -> Option<&Flux> {
    // La pochette d'un podcast est rangée comme une vidéo d'une seule image : ce n'en est pas une.
    flux.iter().find(|f| f.codec_type == "video" && f.disposition.attached_pic == 0)
}

/// `None` si ce n'est ni une vidéo ni un son. Durée à 0 : le fichier ne l'écrit pas, ou FFprobe la devine (AAC brut).
fn lire(json: &[u8]) -> Option<Mesures> {
    let sonde: Sonde = serde_json::from_slice(json).ok()?;
    let image = image_de(&sonde.streams);
    let son = sonde.streams.iter().find(|f| f.codec_type == "audio");
    image.or(son)?;
    let ecrite = || secondes(&sonde.format.duration).or_else(|| sonde.streams.iter().filter_map(|f| secondes(&f.duration)).reduce(f64::max));
    let duree_s = if sonde.format.format_name.as_deref() == Some("aac") { 0.0 } else { ecrite().unwrap_or(0.0) };
    let (largeur, hauteur) = image.map_or((None, None), |f| if f.couchee() { (f.height, f.width) } else { (f.width, f.height) });
    let images_par_s = image.and_then(|f| frequence(&f.avg_frame_rate).or_else(|| frequence(&f.r_frame_rate)));
    let codec = |flux: Option<&Flux>| flux.and_then(|f| f.codec_name.clone());
    Some(Mesures { duree_s, largeur, hauteur, images_par_s, codec_video: codec(image), codec_son: codec(son) })
}

/// La taille telle qu'elle se voit : debout si la vidéo l'est, élargie si ses points ne sont pas carrés. Vaut aussi pour une image.
fn vue(json: &[u8]) -> Option<(u32, u32)> {
    let sonde: Sonde = serde_json::from_slice(json).ok()?;
    let image = image_de(&sonde.streams)?;
    let points = image.sample_aspect_ratio.as_deref().and_then(|s| frequence(&s.replace(':', "/"))).unwrap_or(1.0);
    let groupe = sonde.stream_groups.iter().find(|g| g.r#type == "Tile Grid");
    let entiere = groupe.and_then(|g| g.components.first());
    let couchee = groupe.and_then(|g| angle(&g.side_data_list)).map_or_else(|| image.couchee(), quart);
    let (large, haut) = entiere.map_or((image.width, image.height), |t| (t.width, t.height));
    let (large, haut) = ((f64::from(large?) * points).round() as u32, haut?);
    Some(if couchee { (haut, large) } else { (large, haut) })
}

pub(crate) fn taille_vue(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<(u32, u32), Echec> {
    vue(&sonder(programmes, chemin, arret)?).ok_or(Echec::Refuse)
}

/// Ce qu'une seconde de ce son pèse en WAV 16 bits : ses voies et sa fréquence sont gardées.
pub(crate) fn pcm_par_s(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<f64, Echec> {
    let sonde: Sonde = serde_json::from_slice(&sonder(programmes, chemin, arret)?).map_err(|_| Echec::Refuse)?;
    let son = sonde.streams.iter().find(|f| f.codec_type == "audio");
    let frequence = son.and_then(|f| f.sample_rate.as_deref()?.parse::<f64>().ok());
    frequence.zip(son.and_then(|f| f.channels)).map(|(hz, voies)| hz * f64::from(voies) * 2.0).ok_or(Echec::Refuse)
}

/// Ce qui dit qui sait lire les images, et de quelle table elles ont besoin.
pub(crate) struct Images<'s> {
    pub conteneur: &'s str,
    pub codec: &'s str,
    pub points: &'s str,
    pub transfert: &'s str,
    /// L'instant où le fichier commence : FFmpeg le ramène à zéro, la page le lit tel quel.
    pub depart_s: f64,
}

fn ecrit(champ: &Option<String>) -> &str {
    champ.as_deref().unwrap_or("")
}

impl Sonde {
    pub(crate) fn images(&self) -> Option<Images<'_>> {
        let image = image_de(&self.streams)?;
        Some(Images { conteneur: ecrit(&self.format.format_name), codec: ecrit(&image.codec_name), points: ecrit(&image.pix_fmt), transfert: ecrit(&image.color_transfer), depart_s: ecrit(&self.format.start_time).parse().unwrap_or(0.0) })
    }
}

pub(crate) fn sonde(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<Sonde, Echec> {
    serde_json::from_slice(&sonder(programmes, chemin, arret)?).map_err(|_| Echec::Refuse)
}

/// Des couleurs que tout lecteur affiche : 8 bits, et une teinte pour quatre points.
pub(crate) fn couleurs_ordinaires(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<bool, Echec> {
    let sonde: Sonde = serde_json::from_slice(&sonder(programmes, chemin, arret)?).map_err(|_| Echec::Refuse)?;
    Ok(image_de(&sonde.streams).is_some_and(|f| matches!(f.pix_fmt.as_deref(), Some("yuv420p" | "yuvj420p"))))
}

fn sonder(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<Vec<u8>, Echec> {
    let mut commande = programmes.ffprobe().map_err(|_| Echec::Absent)?;
    commande.args(super::lecteur(chemin)).args(["-of", "json", "-show_entries", CHAMPS]).arg(chemin);
    let mut json = Vec::new();
    executer(commande, DUREE_MAX, arret, |morceau| json.extend_from_slice(morceau))?;
    Ok(json)
}

/// La plus longue durée parmi le premier son et, avec `avec_image`, la première image. `None` si aucune n'est écrite.
pub(crate) fn duree_des_pistes(programmes: &Programmes, chemin: &Path, avec_image: bool, arret: &AtomicBool) -> Result<Option<f64>, Echec> {
    let sonde: Sonde = serde_json::from_slice(&sonder(programmes, chemin, arret)?).map_err(|_| Echec::Refuse)?;
    let son = sonde.streams.iter().find(|f| f.codec_type == "audio");
    let image = image_de(&sonde.streams).filter(|_| avec_image);
    Ok([son, image].into_iter().flatten().filter_map(|f| secondes(&f.duration).or_else(|| horloge(f.tags.duree.as_deref()?))).reduce(f64::max))
}

pub(crate) fn mesurer(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<Mesures, Echec> {
    let mut mesures = lire(&sonder(programmes, chemin, arret)?).ok_or(Echec::Refuse)?;
    if mesures.duree_s == 0.0 {
        mesures.duree_s = parcourir(programmes, chemin, arret)?;
    }
    Ok(mesures)
}

/// La durée comptée en lisant tout le fichier, sans rien décoder.
fn parcourir(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<f64, Echec> {
    let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
    commande.args(super::lecteur(chemin)).args(["-nostats", "-progress", "pipe:1", "-i"]).arg(chemin).args(["-map", "0:V:0?", "-map", "0:a:0?", "-c", "copy", "-f", "null", "-"]);
    let (mut avance, mut duree_s) = (Avance::default(), 0.0);
    executer(commande, patience(0.0), arret, |morceau| duree_s = avance.lire(morceau).unwrap_or(duree_s))?;
    positif(duree_s).ok_or(Echec::Refuse)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_sonde_se_lit_sans_se_tromper_de_sens_ni_de_duree() {
        let tournee = br#"{"streams":[{"codec_type":"video","codec_name":"hevc","width":1920,"height":1080,"avg_frame_rate":"30000/1001","side_data_list":[{"rotation":-90}]},{"codec_type":"audio","codec_name":"aac"}],"format":{"duration":"12.5"}}"#;
        let m = lire(tournee).unwrap();
        assert_eq!((m.largeur, m.hauteur, m.duree_s), (Some(1080), Some(1920), 12.5));
        assert!((m.images_par_s.unwrap() - 29.97).abs() < 0.01);
        assert_eq!((m.codec_video.as_deref(), m.codec_son.as_deref()), (Some("hevc"), Some("aac")));
        // Un podcast avec sa pochette, et une durée que seul le flux connaît.
        let podcast = br#"{"streams":[{"codec_type":"audio","codec_name":"mp3","duration":"61.0"},{"codec_type":"video","codec_name":"mjpeg","width":600,"height":600,"avg_frame_rate":"0/0","disposition":{"attached_pic":1}}],"format":{}}"#;
        let m = lire(podcast).unwrap();
        assert_eq!((m.largeur, m.codec_video, m.duree_s), (None, None, 61.0));
        for vide in ["{}", "[]", r#"{"streams":[{"codec_type":"subtitle"}],"format":{"duration":"3"}}"#] {
            assert_eq!(lire(vide.as_bytes()), None, "{vide}");
        }
        // Une durée absente, impossible ou devinée : à compter en parcourant le fichier.
        for sans in [r#"{"streams":[{"codec_type":"video","width":10,"height":10}],"format":{"duration":"N/A"}}"#, r#"{"streams":[{"codec_type":"audio"}],"format":{"duration":"inf"}}"#, r#"{"streams":[{"codec_type":"audio"}],"format":{"duration":"-3"}}"#, r#"{"streams":[{"codec_type":"audio","duration":"9"}],"format":{"format_name":"aac","duration":"9"}}"#] {
            assert_eq!(lire(sans.as_bytes()).unwrap().duree_s, 0.0, "{sans}");
        }
    }
}
