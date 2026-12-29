//! Servir les médias par plages d'octets : la même réponse dans la fenêtre et au banc. Sans Tauri.
//! Ne reçoit qu'un chemin déjà rendu par `Regie::media` : rien ici ne fabrique un chemin depuis une demande.
mod envoi;
pub mod plage;
mod programmes;

pub use envoi::{envoi, repondre, Envoi};
pub use programmes::{curl, trouver, trouver_installe};

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Une plage servie ne dépasse pas ce morceau.
pub const MORCEAU: u64 = 1024 * 1024;
/// Sans plage (images, son à décoder), le fichier part entier : le couper à un morceau le tronquerait sans le dire.
pub const ENTIER_MAX: u64 = 64 * 1024 * 1024;

pub struct Reponse {
    pub statut: u16,
    pub entetes: Vec<(&'static str, String)>,
    pub corps: Vec<u8>,
}

/// L'adresse que `Regie::media` attend, depuis le chemin demandé (`/m%2F<jeton>` ou `/m/<jeton>`).
pub fn adresse(chemin_demande: &str) -> Option<String> {
    let brut = chemin_demande.trim_start_matches('/');
    percent_encoding::percent_decode_str(brut).decode_utf8().ok().map(|a| a.into_owned())
}

/// `fichier` : ce que `Regie::media` a rendu, ou `None` s'il a refusé.
pub fn servir(methode: &str, plage: Option<&str>, fichier: Option<&Path>) -> Reponse {
    if methode != "GET" && methode != "HEAD" {
        return vide(405, vec![("Allow", "GET, HEAD".into())]);
    }
    let Some(fichier) = fichier else { return vide(404, Vec::new()) };
    match lire(plage, fichier, methode == "HEAD") {
        Ok(reponse) => reponse,
        Err(panne) if panne.kind() == io::ErrorKind::NotFound => vide(404, Vec::new()),
        Err(panne) => {
            // La sorte seulement : le message du système peut nommer un fichier.
            eprintln!("média illisible : {:?}", panne.kind());
            vide(500, Vec::new())
        }
    }
}

fn vide(statut: u16, mut entetes: Vec<(&'static str, String)>) -> Reponse {
    entetes.push(("Content-Length", "0".into()));
    entetes.push(("X-Content-Type-Options", "nosniff".into()));
    Reponse { statut, entetes, corps: Vec::new() }
}

fn lire(plage: Option<&str>, chemin: &Path, sans_corps: bool) -> io::Result<Reponse> {
    // Avant d'ouvrir : ouvrir un tube nommé bloquerait le fil.
    let infos = fs::metadata(chemin)?;
    if !infos.is_file() {
        return Ok(vide(404, Vec::new()));
    }
    let taille = infos.len();
    let mut fichier = File::open(chemin)?;
    let (debut, longueur) = match plage {
        None if taille > ENTIER_MAX => return Ok(vide(413, vec![("Accept-Ranges", "bytes".into())])),
        None => (0, taille),
        Some(texte) => match plage::lire(texte, taille) {
            Some((debut, fin)) => (debut, (fin - debut + 1).min(MORCEAU)),
            None => return Ok(vide(416, vec![("Content-Range", format!("bytes */{taille}"))])),
        },
    };
    let mut corps = Vec::new();
    let mut servis = longueur;
    if !sans_corps {
        fichier.seek(SeekFrom::Start(debut))?;
        fichier.take(longueur).read_to_end(&mut corps)?;
        // Le fichier a pu raccourcir depuis qu'on a lu sa taille : on annonce ce qu'on envoie.
        servis = corps.len() as u64;
    }
    if plage.is_some() && servis == 0 {
        return Ok(vide(404, Vec::new()));
    }
    let mut entetes = vec![
        ("Content-Type", genre(chemin).to_string()),
        ("Content-Length", servis.to_string()),
        ("Accept-Ranges", "bytes".into()),
        ("X-Content-Type-Options", "nosniff".into()),
        ("Cache-Control", "private, max-age=0".into()),
    ];
    if plage.is_some() {
        entetes.push(("Content-Range", format!("bytes {debut}-{}/{taille}", debut + servis - 1)));
    }
    Ok(Reponse { statut: if plage.is_some() { 206 } else { 200 }, entetes, corps })
}

/// Liste fermée : un fichier d'une autre sorte n'est jamais présenté comme une page ou un script.
pub fn genre(chemin: &Path) -> &'static str {
    let extension = chemin.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("mp4" | "m4v") => "video/mp4",
        Some("mov") => "video/quicktime",
        Some("webm") => "video/webm",
        Some("mkv") => "video/x-matroska",
        Some("mp3") => "audio/mpeg",
        Some("m4a") => "audio/mp4",
        Some("wav") => "audio/wav",
        Some("aac") => "audio/aac",
        Some("flac") => "audio/flac",
        Some("ogg") => "audio/ogg",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
