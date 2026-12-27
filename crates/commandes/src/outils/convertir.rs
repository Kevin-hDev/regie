//! Changer de format, sans recompresser ce qui est déjà bon.
use regie_langues::dit;
use super::alleger::{arguments, en_m4a, en_mp4, CARRE};
use super::conduire::{conduire, Ouvrage, illisible};
use super::fabriquer::fabriquer;
use super::faire::{Contexte, Recette, Source};
use super::noms::extension;
use crate::cibles::Choisi;
use crate::erreurs::refus;
use crate::medias::{de_la_famille_mp4, taille_vue, COULEURS_JPEG, POINTS_MAX};
use crate::travaux::Suivi;
use regie_formats::{CodeErreur, Erreur, FormatFichier, Genre, Outil, Rangement};
use std::path::PathBuf;

/// Un WAV pèse ses échantillons : 48 kHz, deux voies, 2 octets.
const OCTETS_WAV_PAR_S: f64 = 192_000.0;

fn deja(message: &str) -> Erreur {
    refus(CodeErreur::DemandeInvalide, message)
}

/// Le même format sous le même nom d'extension ; « .jpeg » et « .jpg » n'en font qu'un.
fn est_deja(choisi: &Choisi, vers: FormatFichier) -> bool {
    let actuelle = choisi.chemin.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let actuelle = if actuelle == "jpeg" { "jpg" } else { &actuelle };
    actuelle == extension(vers)
}

/// `ordinaires` : des couleurs que tout lecteur affiche ; sinon l'image est refaite.
pub(super) fn recette(choisi: &Choisi, source: &Source, vers: FormatFichier, ordinaires: bool) -> Result<Recette, Erreur> {
    use FormatFichier::{M4a, Mp3, Mp4, Wav};
    let (image, son) = (source.mesures.codec_video.as_deref(), source.mesures.codec_son.as_deref());
    let bonne = image == Some("h264") && ordinaires;
    let lisible = vers == Mp4 && bonne && matches!(son, None | Some("aac" | "mp3"));
    if lisible && est_deja(choisi, vers) {
        return Err(deja(dit!("C'est déjà un .mp4 que tout le monde sait lire.")));
    }
    if vers != Mp4 && son.is_none() {
        return Err(deja(dit!("Cette vidéo n'a pas de son.")));
    }
    if vers != Mp4 && choisi.genre == Genre::Son && est_deja(choisi, vers) {
        return Err(deja(&dit!("C'est déjà un .{}.", extension(vers))));
    }
    let arguments = match vers {
        Mp4 if lisible => arguments(&["-map", "0:V:0", "-map", "0:a:0?", "-c", "copy", "-movflags", "+faststart", "-f", "mp4"]),
        Mp4 if bonne => arguments(&["-map", "0:V:0", "-map", "0:a:0?", "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", "-f", "mp4"]),
        Mp4 => en_mp4(&["-crf", "18", "-vf", CARRE], &["-c:a", "aac", "-b:a", "192k"]),
        Mp3 => arguments(&["-map", "0:a:0", "-c:a", "libmp3lame", "-q:a", "2", "-f", "mp3"]),
        Wav => arguments(&["-map", "0:a:0", "-c:a", "pcm_s16le", "-rf64", "auto", "-f", "wav"]),
        M4a if son == Some("aac") => en_m4a(&["-c:a", "copy"]),
        M4a => en_m4a(&["-c:a", "aac", "-b:a", "192k"]),
        _ => return Err(deja(dit!("Cette vidéo ne se convertit pas en image."))),
    };
    let besoin = if vers == Wav { (source.mesures.duree_s * OCTETS_WAV_PAR_S) as u64 } else { choisi.trace.octets };
    Ok(Recette { arguments, besoin })
}

/// `piste` : « 0:g:0 » pour la photo découpée en carreaux d'un téléphone, « 0:V:0 » sinon.
fn vers_image(piste: &str, vers: FormatFichier) -> Vec<String> {
    if vers == FormatFichier::Png {
        return arguments(&["-filter_complex", &format!("[{piste}]null[v]"), "-map", "[v]", "-frames:v", "1", "-c:v", "png", "-f", "image2pipe"]);
    }
    // Le JPEG n'a pas de transparence : ce qui est transparent devient blanc.
    let filtre = format!("[{piste}]format=rgba,split[a][b];[a]drawbox=c=white:t=fill:replace=1[fond];[fond][b]overlay=format=auto,scale={COULEURS_JPEG},format=yuvj444p[v]");
    arguments(&["-filter_complex", &filtre, "-map", "[v]", "-frames:v", "1", "-q:v", "2", "-f", "mjpeg"])
}

pub(super) fn image(contexte: &Contexte, choisi: &Choisi, outil: Outil, nom: &str, suivi: &Suivi<'_>) -> Result<(PathBuf, Rangement), Erreur> {
    let Outil::Convertir { vers } = outil else { return Err(deja(dit!("Cet outil ne prend pas les images."))) };
    if est_deja(choisi, vers) {
        return Err(deja(&dit!("C'est déjà un .{}.", extension(vers))));
    }
    let (large, haut) = taille_vue(&contexte.medias.programmes, &choisi.chemin, suivi.arret).map_err(|e| e.dire(illisible()))?;
    if u64::from(large) * u64::from(haut) > POINTS_MAX {
        return Err(deja(&dit!("Cette image est trop grande pour être convertie ici : {} millions de points au plus.", POINTS_MAX / 1_000_000)));
    }
    let en_carreaux = de_la_famille_mp4(&choisi.chemin).map_err(crate::erreurs::disque)?;
    fabriquer(contexte, choisi, nom, choisi.trace.octets, |sortie| {
        let tirer = |piste| conduire(&contexte.medias.programmes, &Ouvrage { entree: &choisi.chemin, arguments: &vers_image(piste, vers), sortie, duree_s: None }, suivi);
        match en_carreaux.then(|| tirer("0:g:0")) {
            Some(Err(e)) if e.code == CodeErreur::FichierIllisible => tirer("0:V:0"),
            Some(issue) => issue,
            None => tirer("0:V:0"),
        }
    })
}
