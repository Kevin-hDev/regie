//! Ce que FFprobe dit d'un fichier, traduit en ce que l'appli montre.
use crate::programmes::{executer, Echec};
use crate::Programmes;
use regie_formats::Mesures;
use serde::Deserialize;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const DUREE_MAX: Duration = Duration::from_secs(30);
const CHAMPS: &str = "format=duration:stream=codec_type,codec_name,width,height,sample_aspect_ratio,avg_frame_rate,r_frame_rate,duration:stream_disposition=attached_pic:stream_side_data=rotation:stream_tags=rotate";

#[derive(Default, Deserialize)]
#[serde(default)]
struct Sonde {
    format: Format,
    streams: Vec<Flux>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Format {
    duration: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Flux {
    codec_type: String,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    sample_aspect_ratio: Option<String>,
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
        let angle = self.side_data_list.iter().find_map(|d| d.rotation).or_else(|| self.tags.rotate.as_ref()?.parse().ok()).unwrap_or(0.0);
        (angle / 90.0).round() as i64 % 2 != 0
    }
}

/// `None` si ce n'est ni une vidéo ni un son dont on connaît la durée.
fn lire(json: &[u8]) -> Option<Mesures> {
    let sonde: Sonde = serde_json::from_slice(json).ok()?;
    // La pochette d'un podcast est rangée comme une vidéo d'une seule image : ce n'en est pas une.
    let image = sonde.streams.iter().find(|f| f.codec_type == "video" && f.disposition.attached_pic == 0);
    let son = sonde.streams.iter().find(|f| f.codec_type == "audio");
    image.or(son)?;
    let duree_s = secondes(&sonde.format.duration).or_else(|| sonde.streams.iter().filter_map(|f| secondes(&f.duration)).reduce(f64::max))?;
    let (largeur, hauteur) = image.map_or((None, None), |f| if f.couchee() { (f.height, f.width) } else { (f.width, f.height) });
    let images_par_s = image.and_then(|f| frequence(&f.avg_frame_rate).or_else(|| frequence(&f.r_frame_rate)));
    let codec = |flux: Option<&Flux>| flux.and_then(|f| f.codec_name.clone());
    Some(Mesures { duree_s, largeur, hauteur, images_par_s, codec_video: codec(image), codec_son: codec(son) })
}

/// La taille telle qu'elle se voit : debout si la vidéo l'est, élargie si ses points ne sont pas carrés. Vaut aussi pour une image.
fn vue(json: &[u8]) -> Option<(u32, u32)> {
    let sonde: Sonde = serde_json::from_slice(json).ok()?;
    let image = sonde.streams.iter().find(|f| f.codec_type == "video" && f.disposition.attached_pic == 0)?;
    let points = image.sample_aspect_ratio.as_deref().and_then(|s| frequence(&s.replace(':', "/"))).unwrap_or(1.0);
    let (large, haut) = ((f64::from(image.width?) * points).round() as u32, image.height?);
    Some(if image.couchee() { (haut, large) } else { (large, haut) })
}

pub(crate) fn taille_vue(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<(u32, u32), Echec> {
    vue(&sonder(programmes, chemin, arret)?).ok_or(Echec::Refuse)
}

fn sonder(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<Vec<u8>, Echec> {
    let mut commande = programmes.ffprobe().map_err(|_| Echec::Absent)?;
    commande.args(["-of", "json", "-show_entries", CHAMPS]).arg(chemin);
    let mut json = Vec::new();
    executer(commande, DUREE_MAX, arret, |morceau| json.extend_from_slice(morceau))?;
    Ok(json)
}

pub(crate) fn mesurer(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<Mesures, Echec> {
    lire(&sonder(programmes, chemin, arret)?).ok_or(Echec::Refuse)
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
        for vide in ["{}", "[]", r#"{"streams":[{"codec_type":"video","width":10,"height":10}],"format":{"duration":"N/A"}}"#, r#"{"streams":[{"codec_type":"audio"}],"format":{"duration":"inf"}}"#, r#"{"streams":[{"codec_type":"audio"}],"format":{"duration":"-3"}}"#, r#"{"streams":[{"codec_type":"subtitle"}],"format":{"duration":"3"}}"#] {
            assert_eq!(lire(vide.as_bytes()), None, "{vide}");
        }
    }
}
