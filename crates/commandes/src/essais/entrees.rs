//! Ce que FFmpeg a le droit d'ouvrir : le fichier qu'on lui donne, jamais ceux que ce fichier cite.
use super::plateau::{fabriquer, programmes};
use super::*;
use crate::medias::{lecteur, mesurer, taille_vue};
use crate::programmes::executer;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const IMAGE: &str = "-f lavfi -i testsrc2=s=64x64:r=25:d=0.4";
const SON: &str = "-f lavfi -i sine=d=0.4";

/// Comme Régie l'ouvre. `None` : refusé.
fn ouvrir_avec_ffmpeg(chemin: &Path) -> Option<()> {
    let mut commande = programmes().ffmpeg().unwrap();
    commande.args(lecteur(chemin)).arg("-i").arg(chemin).args(["-f", "null", "-"]);
    executer(commande, Duration::from_secs(30), &AtomicBool::new(false), |_| {}).ok()
}

#[test]
fn chaque_format_accepte_s_ouvre() {
    let dossier = tempfile::tempdir().unwrap();
    let h264 = "-c:v libx264 -pix_fmt yuv420p -c:a aac";
    let mut faits: Vec<(String, String)> = ["mp4", "mov", "m4v", "mkv", "flv", "3gp"].map(|e| (format!("film.{e}"), format!("{IMAGE} {SON} {h264}"))).into();
    faits.extend(["avi", "mts", "m2ts", "mpg", "mpeg", "wmv"].map(|e| (format!("film.{e}"), format!("{IMAGE} {SON}"))));
    faits.push(("film.mxf".into(), format!("{IMAGE} {SON} -c:v mpeg2video -ar 48000")));
    faits.push(("brut.mpg".into(), format!("{IMAGE} -c:v mpeg2video -f mpeg2video")));
    faits.extend(["mp3", "wav", "m4a", "aac", "flac", "aif", "aiff", "wma"].map(|e| (format!("voix.{e}"), SON.into())));
    faits.extend(["ogg", "opus"].map(|e| (format!("voix.{e}"), format!("{SON} -ar 48000 -c:a flac -f ogg"))));
    faits.extend(["jpg", "jpeg", "png", "gif", "tif", "tiff", "bmp"].map(|e| (format!("photo.{e}"), format!("{IMAGE} -frames:v 1"))));
    faits.push(("animee.png".into(), format!("{IMAGE} -f apng")));
    let mut chemins: Vec<(String, std::path::PathBuf)> = faits
        .into_iter()
        .map(|(nom, arguments)| {
            let chemin = dossier.path().join(&nom);
            fabriquer(&chemin, &arguments);
            (nom, chemin)
        })
        .collect();
    // Des noms que FFmpeg prend pour une série d'images.
    for extension in ["jpg", "png", "gif", "tif", "bmp"] {
        for nom in ["photo {1}", "rendu%02d"].map(|n| format!("{n}.{extension}")) {
            let chemin = dossier.path().join(&nom);
            fs::copy(dossier.path().join(format!("photo.{extension}")), &chemin).unwrap();
            chemins.push((nom, chemin));
        }
    }
    for (nom, chemin) in chemins {
        assert!(ouvrir_avec_ffmpeg(&chemin).is_some(), "{nom}");
        assert!(mesurer(&programmes(), &chemin, &AtomicBool::new(false)).is_ok(), "{nom}");
        assert!(nom.starts_with("voix") || taille_vue(&programmes(), &chemin, &AtomicBool::new(false)).is_ok_and(|vue| vue == (64, 64)), "{nom}");
    }
}

/// Une archive décompressée garde ses liens : le piège et le lien posé à côté suffiraient à sortir une vidéo privée de son dossier.
#[cfg(unix)]
#[test]
fn un_faux_media_ne_fait_lire_aucun_autre_fichier() {
    let dossier = tempfile::tempdir().unwrap();
    let (source, ailleurs) = (dossier.path().join("source"), dossier.path().join("ailleurs"));
    fs::create_dir_all(&source).unwrap();
    fs::create_dir_all(&ailleurs).unwrap();
    fabriquer(&ailleurs.join("secret.mp4"), IMAGE);
    fabriquer(&ailleurs.join("secret.ts"), IMAGE);
    fabriquer(&ailleurs.join("secret.png"), &format!("{IMAGE} -frames:v 1"));
    fabriquer(&ailleurs.join("secret.jpg"), &format!("{IMAGE} -frames:v 1"));
    for (secret, lien) in [("secret.mp4", "lien.mp4"), ("secret.ts", "lien.ts"), ("secret.png", "a0.png"), ("secret.jpg", "b0.jpg")] {
        std::os::unix::fs::symlink(ailleurs.join(secret), source.join(lien)).unwrap();
    }
    let hls = "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:1,\nlien.ts\n#EXT-X-ENDLIST\n";
    for (nom, contenu) in [("liste.mp4", "ffconcat version 1.0\nfile lien.mp4\n"), ("liste.mp3", "ffconcat version 1.0\nfile lien.mp4\n"), ("direct.mp4", hls), ("direct.ts", hls), ("a%01d.png", "x"), ("b%01d.jpg", "x")] {
        let piege = source.join(nom);
        fs::write(&piege, contenu).unwrap();
        assert!(ouvrir_avec_ffmpeg(&piege).is_none(), "{nom}");
        assert!(taille_vue(&programmes(), &piege, &AtomicBool::new(false)).is_err(), "{nom}");
    }
}
