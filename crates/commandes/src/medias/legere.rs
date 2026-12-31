//! Les images qu'un montage lit à la place des fichiers de départ : copie légère, copie pleine taille, photo.
use super::vignette::Image;
use super::{patience, poids_video, Avance, Medias};
use crate::pose::place;
use crate::programmes::{executer, Echec};
use regie_formats::Mesures;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Petit côté de la copie qu'on monte.
pub(crate) const LEGER: u32 = 540;
/// Grand côté d'une photo.
const PHOTO: u32 = 3840;
/// Le transfert des couleurs décide seul qu'une vidéo est HDR, et de sa table. Elles sont calculées dans les essais de l'éditeur.
const TABLES: [(&str, &str, &[u8]); 2] = [("arib-std-b67", "hlg-vers-709", include_bytes!("tables/hlg-vers-709.cube")), ("smpte2084", "pq-vers-709", include_bytes!("tables/pq-vers-709.cube"))];

pub(crate) fn hdr(transfert: &str) -> bool {
    TABLES.iter().any(|(t, ..)| *t == transfert)
}

/// Ce qu'une copie doit reprendre du départ.
pub(crate) struct Depart<'d> {
    pub chemin: &'d Path,
    pub transfert: &'d str,
    pub mesures: &'d Mesures,
}

impl Medias {
    /// Sans son. Les instants sont ceux du départ : un instant désigne la même image dans les deux.
    pub(crate) fn copier_les_images(&self, cle: &str, depart: &Depart<'_>, petit_cote: u32, crf: u8, arret: &AtomicBool, avancer: &mut dyn FnMut(f64)) -> Result<PathBuf, Echec> {
        let taille = super::filtre(petit_cote);
        let table = TABLES.iter().find(|(t, ..)| *t == depart.transfert);
        let filtre = match table {
            None => format!("{taille},format=yuv420p"),
            // La table est nommée sans chemin, et FFmpeg lancé dans son dossier : aucun chemin à échapper dans un filtre.
            Some((_, nom, octets)) => {
                match self.copies.trouver(nom, "cube") {
                    Some(prete) => self.copies.servi(&prete),
                    None => drop(self.copies.fabriquer(nom, "cube", |sortie| std::fs::write(sortie, octets).map_err(Echec::from))?),
                }
                format!("{taille}:in_color_matrix=bt2020:in_range=limited:out_range=full:flags=bilinear+accurate_rnd+full_chroma_inp+full_chroma_int,format=gbrp10le,lut3d=file={nom}.cube:interp=tetrahedral,setparams=colorspace=gbr:color_primaries=bt709:color_trc=bt709:range=full,scale=out_color_matrix=bt709:out_range=limited:flags=accurate_rnd+full_chroma_int,format=yuv420p")
            }
        };
        let points = depart.mesures.largeur.zip(depart.mesures.hauteur).map_or(0.0, |(l, h)| {
            let echelle = (f64::from(petit_cote) / f64::from(l.min(h).max(1))).min(1.0);
            f64::from(l) * f64::from(h) * echelle * echelle
        });
        std::fs::create_dir_all(&self.copies.dossier)?;
        place::verifier(&[(&self.copies.dossier, poids_video(points / 10.0, depart.mesures))]).map_err(|_| Echec::from(std::io::Error::from(std::io::ErrorKind::StorageFull)))?;
        let octets_max = place::octets_max(poids_video(points, depart.mesures));
        let duree_s = depart.mesures.duree_s;
        self.copies.fabriquer(cle, "mp4", |sortie| {
            let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
            commande.args(["-nostats", "-stats_period", "1", "-progress", "pipe:1", "-i"]).arg(depart.chemin);
            commande.args(["-map", "0:V:0", "-vf", &filtre, "-c:v", "libx264", "-preset", "veryfast", "-crf", &crf.to_string(), "-g", "15", "-fps_mode", "passthrough"]);
            if table.is_some() {
                commande.current_dir(&self.copies.dossier).args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"]);
            }
            commande.args(["-movflags", "+faststart", "-f", "mp4", "-fs", &octets_max.to_string()]).arg(sortie);
            let mut avance = Avance::default();
            executer(commande, patience(duree_s), arret, |morceau| {
                if let Some(secondes) = avance.lire(morceau) {
                    avancer(secondes / duree_s);
                }
            })?;
            // Arrivé à sa borne, FFmpeg s'arrête sans le dire.
            if sortie.metadata()?.len() >= octets_max { Err(Echec::Refuse) } else { Ok(()) }
        })
    }

    /// Redressée, 3 840 au plus ; en PNG si elle a de la transparence.
    pub(crate) fn copier_la_photo(&self, cle: &str, image: &Image, arret: &AtomicBool) -> Result<PathBuf, Echec> {
        let points = super::sonde(&self.programmes, &image.chemin, arret)?.images().map(|i| i.points.to_owned()).unwrap_or_default();
        let transparente = ["rgba", "bgra", "argb", "abgr", "ya8", "ya16", "yuva", "gbrap", "pal8"].iter().any(|t| points.starts_with(t));
        let reduire = format!("scale=w='min({PHOTO},iw)':h='min({PHOTO},ih)':force_original_aspect_ratio=decrease");
        let (extension, filtre, codec): (_, _, &[&str]) = match transparente {
            true => ("png", format!("{reduire},format=rgba"), &["-c:v", "png"]),
            false => ("jpg", format!("{reduire}:{},setsar=1,format=yuvj420p", super::COULEURS_JPEG), &["-c:v", "mjpeg", "-q:v", "3"]),
        };
        self.reduire_l_image(&self.copies, cle, image, extension, &filtre, codec, arret)
    }
}
