//! Chaque recette sur de vrais médias : conteneur, codecs, taille d'image, durée, et l'original intact.
use super::outils::*;
use super::plateau::{fabriquer, programmes, FFMPEG};
use super::*;
use regie_formats::Cible;
use std::process::Command;


fn flux(chemin: &Path, filtre: &[&str]) -> Vec<u8> {
    let sortie = Command::new(FFMPEG).args(["-v", "error", "-nostdin", "-i"]).arg(chemin).args(filtre).output().unwrap();
    assert!(sortie.status.success(), "{filtre:?}");
    sortie.stdout
}

pub(super) fn empreinte_image(chemin: &Path) -> Vec<u8> {
    flux(chemin, &["-map", "0:V:0", "-c", "copy", "-f", "md5", "-"])
}

fn point(chemin: &Path, filtre: &str) -> Vec<u8> {
    flux(chemin, &["-frames:v", "1", "-vf", filtre, "-pix_fmt", "rgb24", "-f", "rawvideo", "-"])
}

fn lufs(chemin: &Path) -> f64 {
    let sortie = Command::new(FFMPEG).args(["-v", "info", "-nostats", "-i"]).arg(chemin).args(["-map", "0:a:0", "-af", crate::pose::niveau::MESURE, "-f", "null", "-"]).output().unwrap();
    crate::pose::niveau::lire(&String::from_utf8_lossy(&sortie.stderr)).unwrap().lufs
}

/// (codec image, codec son, largeur, hauteur)
type Attendu = (Option<&'static str>, Option<&'static str>, Option<u32>, Option<u32>);

fn verifier(banc: &Banc, fichier: &Value, depart: &str, outil: Value, nom: &str, attendu: Attendu) -> PathBuf {
    let original = banc.chemin("videos").join(depart);
    let (avant, duree) = (banc.empreinte_de(&original), (!depart.ends_with(".png") && !depart.ends_with(".jpg")).then(|| mesures(&original).duree_s));
    let fait = banc.fait(fichier, outil.clone()).unwrap_or_else(|e| unreachable!("{nom} : {e}"));
    let ouvrage = fait.ouvrage.clone().unwrap();
    assert_eq!(ouvrage.nom, nom);
    let chemin = banc.ouvrage(&fait);
    assert_eq!(ouvrage.octets, fs::metadata(&chemin).unwrap().len());
    assert_eq!(banc.empreinte_de(&original), avant, "{nom}");
    if nom.ends_with(".jpg") || nom.ends_with(".png") {
        return chemin;
    }
    let m = mesures(&chemin);
    assert_eq!((m.codec_video.as_deref(), m.codec_son.as_deref(), m.largeur, m.hauteur), attendu, "{nom}");
    assert!((m.duree_s - duree.unwrap()).abs() < 1.0, "{nom} : {}", m.duree_s);
    chemin
}

/// Ligne 1.
#[test]
fn chaque_ligne_du_tableau_fabrique_son_fichier() {
    let banc = banc(programmes());
    let film = media_source(&banc, "film.mp4", BRUIT);
    let mov = media_source(&banc, "clip.mov", BRUIT);
    let voix = media_source(&banc, "voix.wav", "-f lavfi -i sine=d=2 -af volume=0.3");
    let image = media_source(&banc, "image.png", "-f lavfi -i color=red:s=64x48 -frames:v 1");
    let h264 = (Some("h264"), Some("aac"), Some(320), Some(180));
    let son = |codec| (None, Some(codec), None, None);
    for force in ["leger", "moyen", "fort"] {
        let nom = if force == "leger" { "film allégé.mp4".to_owned() } else { format!("film allégé {}.mp4", if force == "moyen" { 2 } else { 3 }) };
        verifier(&banc, &film, "film.mp4", alleger(force), &nom, h264);
    }
    verifier(&banc, &voix, "voix.wav", alleger("moyen"), "voix allégé.m4a", son("aac"));
    verifier(&banc, &mov, "clip.mov", convertir("mp4"), "clip converti.mp4", h264);
    verifier(&banc, &film, "film.mp4", convertir("mp3"), "film.mp3", son("mp3"));
    verifier(&banc, &film, "film.mp4", convertir("wav"), "film.wav", son("pcm_s16le"));
    verifier(&banc, &film, "film.mp4", convertir("m4a"), "film.m4a", son("aac"));
    verifier(&banc, &voix, "voix.wav", convertir("mp3"), "voix converti.mp3", son("mp3"));
    verifier(&banc, &voix, "voix.wav", convertir("m4a"), "voix converti.m4a", son("aac"));
    let mp3 = json!({ "type": "source", "source": "s", "chemin": "voix converti.mp3" });
    verifier(&banc, &mp3, "voix converti.mp3", convertir("wav"), "voix converti.wav", son("pcm_s16le"));
    let jpg = verifier(&banc, &image, "image.png", convertir("jpg"), "image converti.jpg", (None, None, None, None));
    assert!(fs::read(&jpg).unwrap().starts_with(&[0xff, 0xd8]));
    let jpg = json!({ "type": "source", "source": "s", "chemin": "image converti.jpg" });
    let png = verifier(&banc, &jpg, "image converti.jpg", convertir("png"), "image converti.png", (None, None, None, None));
    assert!(fs::read(&png).unwrap().starts_with(b"\x89PNG"));
    verifier(&banc, &film, "film.mp4", json!({ "type": "volume", "lufs": -14.0 }), "film volume réglé.mp4", h264);
    verifier(&banc, &voix, "voix.wav", json!({ "type": "volume", "lufs": -14.0 }), "voix volume réglé.m4a", son("aac"));
    let vertical = json!({ "type": "vertical", "cadrage": { "type": "bandes" } });
    verifier(&banc, &film, "film.mp4", vertical, "film vertical.mp4", (Some("h264"), Some("aac"), Some(1080), Some(1920)));
}

/// Ligne 4.
#[test]
fn une_taille_visee_est_tenue_et_le_minimum_refuse() {
    let banc = banc(programmes());
    let gros = media_source(&banc, "gros.mp4", "-f lavfi -i testsrc2=s=640x360:r=25:d=4,noise=alls=40:allf=t -f lavfi -i sine=d=4 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -shortest");
    let vise = |octets: u64| json!({ "type": "alleger", "comment": { "type": "taille", "octets": octets } });
    for octets in [1_500_000_u64, 700_000, 250_000] {
        let fait = banc.fait(&gros, vise(octets)).unwrap();
        let pese = fait.ouvrage.unwrap().octets;
        assert!(pese <= octets && pese > octets / 3, "{octets} : {pese}");
    }
    assert_eq!(banc.fait(&gros, vise(50_000_000)).unwrap_err(), "Ce fichier fait déjà moins que ça.");
    let long = media_source(&banc, "long.mp4", "-f lavfi -i testsrc2=s=320x180:r=25:d=20,noise=alls=40:allf=t -f lavfi -i sine=d=20 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -shortest");
    assert_eq!(banc.fait(&long, vise(200_000)).unwrap_err(), "Trop petit pour cette vidéo : il lui faut au moins 0,4 Mo.");
    assert!(!noms(&banc.chemin("videos")).iter().any(|n| n.starts_with("long all") || n.starts_with('.')));
}

/// Ligne 8.
#[test]
fn le_volume_demande_est_atteint_et_l_image_est_copiee() {
    let banc = banc(programmes());
    let film = media_source(&banc, "film.mp4", "-f lavfi -i testsrc2=s=160x90:r=25:d=4 -f lavfi -i sine=f=1000:r=48000:d=4,volume=0.3 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -shortest");
    for voulu in [-14.0, -20.0] {
        let fait = banc.fait(&film, json!({ "type": "volume", "lufs": voulu })).unwrap();
        let chemin = banc.ouvrage(&fait);
        assert!((lufs(&chemin) - voulu).abs() <= 0.5, "{voulu} : {}", lufs(&chemin));
        assert_eq!(empreinte_image(&chemin), empreinte_image(&banc.chemin("videos/film.mp4")));
    }
}

/// Fort puis faible : la mesure ne doit rien fausser, sinon le gain part de travers.
#[test]
fn un_son_qui_change_de_niveau_arrive_au_volume_demande() {
    let banc = banc(programmes());
    let son = media_source(&banc, "voix.wav", "-f lavfi -i sine=f=1000:r=48000:d=20 -af volume=0.05:enable='lt(t,6)'");
    let fait = banc.fait(&son, json!({ "type": "volume", "lufs": -14.0 })).unwrap();
    let mesure = lufs(&banc.ouvrage(&fait));
    assert!((mesure + 14.0).abs() <= 0.5, "{mesure}");
}

/// La durée du fichier est celle de sa plus longue piste : le son tiré n'a que la sienne.
#[test]
fn un_son_plus_court_que_l_image_se_tire_et_un_fichier_tronque_reste_refuse() {
    let banc = banc(programmes());
    let court = media_source(&banc, "court.mp4", "-f lavfi -i testsrc2=s=160x90:r=25:d=4 -f lavfi -i sine=d=2 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac");
    let fait = banc.fait(&court, convertir("mp3")).unwrap();
    assert!((mesures(&banc.ouvrage(&fait)).duree_s - 2.0).abs() < 0.2);

    let coupe = media_source(&banc, "coupe.mp4", "-f lavfi -i sine=d=8 -c:a aac -movflags +faststart");
    let chemin = banc.chemin("videos/coupe.mp4");
    let octets = fs::read(&chemin).unwrap();
    fs::write(&chemin, &octets[..octets.len() / 2]).unwrap();
    assert_eq!(banc.fait(&coupe, convertir("mp3")).unwrap_err(), "Le fichier fabriqué ne se relit pas. Recommence.");
}

/// Un enregistrement de navigateur ne porte pas sa durée : elle se compte en le parcourant.
#[test]
#[cfg_attr(windows, ignore = "le FFmpeg livré lit ces formats, il ne sait pas les fabriquer")]
fn un_fichier_sans_duree_ecrite_se_mesure_et_se_convertit() {
    let banc = banc(programmes());
    let direct = media_source(&banc, "direct.webm", "-f lavfi -i testsrc2=s=160x90:r=25:d=3 -f lavfi -i sine=d=3 -c:v libvpx -c:a libopus -live 1 -f webm");
    let cible: Cible = serde_json::from_value(direct.clone()).unwrap();
    let Reponse::ExaminerFichier(vu) = banc.ok(json!({ "type": "examiner_fichier", "fichier": cible })) else { unreachable!() };
    assert!((vu.duree_s.unwrap() - 3.0).abs() <= 0.2, "{:?}", vu.duree_s);
    let fait = banc.fait(&direct, convertir("mp4")).unwrap();
    assert!((mesures(&banc.ouvrage(&fait)).duree_s - 3.0).abs() <= 0.3);
}

/// Ligne 9.
#[test]
fn les_trois_cadrages_sortent_en_vertical_et_le_recadrage_montre_la_gauche() {
    let banc = banc(programmes());
    let film = media_source(&banc, "deux.mp4", "-f lavfi -i color=red:s=320x360:d=2 -f lavfi -i color=blue:s=320x360:d=2 -filter_complex hstack -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    for cadrage in [json!({ "type": "bandes" }), json!({ "type": "flou" }), json!({ "type": "recadrer", "x": 0.0, "y": 0.5 })] {
        let fait = banc.fait(&film, json!({ "type": "vertical", "cadrage": cadrage })).unwrap();
        let chemin = banc.ouvrage(&fait);
        let m = mesures(&chemin);
        assert_eq!((m.largeur, m.hauteur), (Some(1080), Some(1920)), "{cadrage}");
        if cadrage["type"] == "recadrer" {
            // Toute l'image est rouge : la moitié bleue, à droite, est restée dehors.
            for coin in ["crop=8:8:8:960,scale=1:1", "crop=8:8:1060:960,scale=1:1"] {
                let p = point(&chemin, coin);
                assert!(p[0] > 200 && p[2] < 60, "{coin} : {p:?}");
            }
        }
    }
    let debout = media_source(&banc, "debout.mp4", "-f lavfi -i color=red:s=108x192:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let bandes = json!({ "type": "vertical", "cadrage": { "type": "bandes" } });
    assert_eq!(banc.fait(&debout, bandes).unwrap_err(), "Cette vidéo est déjà en vertical.");
}

/// Ligne 10.
#[test]
fn les_fichiers_biscornus_passent() {
    let banc = banc(programmes());
    let dossier = banc.chemin("videos");
    let couchee = media_source(&banc, "couchee.mp4", BRUIT);
    fabriquer(&dossier.join("tournee.mp4"), &format!("-display_rotation 90 -i {} -c copy", dossier.join("couchee.mp4").display()));
    let tournee = json!({ "type": "source", "source": "s", "chemin": "tournee.mp4" });
    let allonge = media_source(&banc, "points.mp4", "-f lavfi -i testsrc2=s=160x180:r=25:d=2,noise=alls=40:allf=t,setsar=2 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let impair = media_source(&banc, "impair.mp4", "-f lavfi -i testsrc2=s=321x181:r=25:d=2,noise=alls=40:allf=t -c:v libx264 -preset ultrafast -pix_fmt yuv444p");
    for (fichier, taille) in [(&couchee, (320, 180)), (&tournee, (180, 320)), (&allonge, (320, 180)), (&impair, (320, 180))] {
        let fait = banc.fait(fichier, alleger("fort")).unwrap_or_else(|e| unreachable!("{fichier} : {e}"));
        let m = mesures(&banc.ouvrage(&fait));
        assert_eq!((m.largeur, m.hauteur), (Some(taille.0), Some(taille.1)), "{fichier}");
    }
    let cible: Cible = serde_json::from_value(allonge).unwrap();
    let Reponse::ExaminerFichier(vu) = banc.ok(json!({ "type": "examiner_fichier", "fichier": cible })) else { unreachable!() };
    assert_eq!((vu.largeur, vu.hauteur, vu.son), (Some(320), Some(180), false));
    assert!(vu.affiche.is_some() && vu.poids.is_some());

    fabriquer(&dossier.join("pochette.jpg"), "-f lavfi -i color=red:s=64x64 -frames:v 1");
    fabriquer(&dossier.join("son.mp3"), &format!("-f lavfi -i sine=d=2 -i {} -map 0 -map 1 -c:a libmp3lame -b:a 320k -c:v copy -disposition:v attached_pic", dossier.join("pochette.jpg").display()));
    let pochette = json!({ "type": "source", "source": "s", "chemin": "son.mp3" });
    for outil in [alleger("fort"), convertir("wav"), json!({ "type": "volume", "lufs": -14.0 })] {
        let fait = banc.fait(&pochette, outil).unwrap();
        assert_eq!(mesures(&banc.ouvrage(&fait)).codec_video, None);
    }

    let vide = media_source(&banc, "vide.png", "-f lavfi -i color=red@0.0:s=32x32,format=rgba -frames:v 1");
    let fait = banc.fait(&vide, convertir("jpg")).unwrap();
    let blanc = point(&banc.ouvrage(&fait), "scale=1:1");
    assert!(blanc.iter().all(|o| *o > 245), "{blanc:?}");

    let muette = media_source(&banc, "muette.mp4", "-f lavfi -i testsrc2=s=160x90:r=25:d=2 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    assert_eq!(banc.fait(&muette, convertir("mp3")).unwrap_err(), "Cette vidéo n'a pas de son.");
    assert_eq!(banc.fait(&muette, json!({ "type": "volume", "lufs": -14.0 })).unwrap_err(), "Cette vidéo n'a pas de son.");
}
