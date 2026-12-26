//! Ce que la boîte à outils promet et ses cas de fichiers : poids annoncé, noms, cas de travers.
use super::outils_recettes::empreinte_image;
use super::outils::*;
use super::plateau::programmes;
use super::*;
use crate::medias::couleurs_ordinaires;
use regie_formats::{Cible, CodeErreur, Genre, GenreTravail};
use std::sync::atomic::AtomicBool;

fn examine(banc: &Banc, fichier: &Value) -> regie_formats::FichierExamine {
    let cible: Cible = serde_json::from_value(fichier.clone()).unwrap();
    let Reponse::ExaminerFichier(vu) = banc.ok(json!({ "type": "examiner_fichier", "fichier": cible })) else { unreachable!() };
    vu
}

/// Sur un clip très court, le tampon de l'encodeur et le conteneur pèsent autant que l'image.
#[test]
fn le_poids_annonce_n_est_jamais_depasse() {
    let banc = banc(programmes());
    let mut depasses = Vec::new();
    for duree in [1, 3] {
        let film = media_source(&banc, &format!("bruit{duree}.mp4"), &format!("-f lavfi -i testsrc2=s=720x1280:r=25:d={duree},noise=alls=40:allf=t -f lavfi -i sine=d={duree} -c:v libx264 -preset ultrafast -crf 10 -pix_fmt yuv420p -c:a aac -shortest"));
        let poids = examine(&banc, &film).poids.unwrap();
        for (force, annonce) in [("leger", poids.leger), ("moyen", poids.moyen), ("fort", poids.fort)] {
            let pese = banc.fait(&film, alleger(force)).unwrap().ouvrage.unwrap().octets;
            if let Some(annonce) = annonce.filter(|a| pese > *a) {
                depasses.push((duree, force, pese, annonce));
            }
        }
    }
    assert!(depasses.is_empty(), "{depasses:?}");
}

/// Sans le mot, la version convertie passait pour un original plus récent et prenait sa place.
#[test]
fn une_version_convertie_ne_prend_pas_la_place_de_l_original() {
    let banc = banc(programmes());
    let son = media_source(&banc, "Entretien/voix.wav", "-f lavfi -i sine=d=1");
    media_source(&banc, "Pain/montage.mp4", BRUIT);
    let image = media_source(&banc, "Pain/couverture.jpg", "-f lavfi -i color=red:s=64x64 -frames:v 1");
    banc.ok(json!({ "type": "relire_sources" }));
    let pieces = |titre: &str| banc.detail(titre).fiche.pieces.into_iter().map(|(role, p)| (role, p.chemin)).collect::<Vec<_>>();
    let avant = (pieces("Entretien"), pieces("Pain"));
    assert_eq!(banc.fait(&son, convertir("mp3")).unwrap().ouvrage.unwrap().nom, "voix converti.mp3");
    assert_eq!(banc.fait(&image, convertir("png")).unwrap().ouvrage.unwrap().nom, "couverture converti.png");
    banc.ok(json!({ "type": "relire_sources" }));
    assert_eq!((pieces("Entretien"), pieces("Pain")), avant);
}

#[test]
fn un_lot_plus_grand_que_la_place_ne_part_pas_a_moitie() {
    let banc = banc(programmes());
    let un = media_source(&banc, "un.mp4", BRUIT);
    let deux = media_source(&banc, "deux.mp4", BRUIT);
    for _ in 0..99 {
        let attente = |suivi: &crate::travaux::Suivi<'_>| loop {
            suivi.continuer()?;
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        banc.regie.travaux.lancer(GenreTravail::Copie, None, None, attente).unwrap();
    }
    assert_eq!(code(banc.agir(json!({ "type": "transformer", "fichiers": [un, deux], "outil": alleger("fort") }))), CodeErreur::Plein);
    assert!(banc.transformations().is_empty());
}

#[test]
fn regler_le_volume_ne_coupe_pas_le_son_qui_depasse_l_image() {
    let banc = banc(programmes());
    let long = media_source(&banc, "long.mp4", "-f lavfi -i testsrc2=s=160x90:r=25:d=2 -f lavfi -i sine=d=4 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac");
    let fait = banc.fait(&long, json!({ "type": "volume", "lufs": -14.0 })).unwrap();
    assert!((mesures(&banc.ouvrage(&fait)).duree_s - 4.0).abs() < 0.2);
}

#[test]
fn un_mp4_sans_image_est_un_son() {
    let banc = banc(programmes());
    let voix = media_source(&banc, "voix.mp4", "-f lavfi -i anoisesrc=d=3:a=0.3 -c:a aac -b:a 256k");
    assert_eq!(examine(&banc, &voix).genre, Genre::Son);
    assert_eq!(banc.fait(&voix, alleger("fort")).unwrap().ouvrage.unwrap().nom, "voix allégé.m4a");
    let vertical = json!({ "type": "vertical", "cadrage": { "type": "bandes" } });
    assert_eq!(banc.fait(&voix, vertical).unwrap_err(), "« voix.mp4 » : cet outil ne prend pas les sons.");
}

#[test]
fn convertir_ne_recompresse_pas_une_image_deja_lisible() {
    let banc = banc(programmes());
    let film = media_source(&banc, "clip.mov", "-f lavfi -i testsrc2=s=160x90:r=25:d=2 -f lavfi -i sine=d=2 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a pcm_s16le");
    let fait = banc.fait(&film, convertir("mp4")).unwrap();
    let chemin = banc.ouvrage(&fait);
    assert_eq!(mesures(&chemin).codec_son.as_deref(), Some("aac"));
    assert_eq!(empreinte_image(&chemin), empreinte_image(&banc.chemin("videos/clip.mov")));
}

/// Un appareil photo filme souvent en H.264 à 10 bits : copiée telle quelle, l'image resterait noire sur bien des téléphones.
#[test]
fn convertir_refait_une_image_que_tout_le_monde_ne_lit_pas() {
    let banc = banc(programmes());
    for (nom, son) in [("camera.mov", "pcm_s16le"), ("camera.mp4", "aac")] {
        let film = media_source(&banc, nom, &format!("-f lavfi -i testsrc2=s=160x90:r=25:d=1 -f lavfi -i sine=d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv422p10le -c:a {son}"));
        let fait = banc.fait(&film, convertir("mp4")).unwrap();
        assert!(couleurs_ordinaires(&programmes(), &banc.ouvrage(&fait), &AtomicBool::new(false)).unwrap(), "{nom}");
    }
}

/// La taille d'un carreau n'est pas celle de la photo.
#[cfg(target_os = "macos")]
#[test]
fn une_photo_en_carreaux_dit_sa_vraie_taille() {
    let banc = banc(programmes());
    media_source(&banc, "grande.png", "-f lavfi -i testsrc2=s=4032x3024 -frames:v 1");
    let [png, heic] = ["videos/grande.png", "videos/photo.heic"].map(|nom| banc.chemin(nom));
    assert!(std::process::Command::new("/usr/bin/sips").args(["-s", "format", "heic"]).arg(png).arg("--out").arg(heic).output().unwrap().status.success());
    let taille = |nom: &str| {
        let vu = examine(&banc, &json!({ "type": "source", "source": "s", "chemin": nom }));
        (vu.largeur, vu.hauteur)
    };
    assert_eq!(taille("photo.heic"), (Some(4032), Some(3024)));

    // La même, prise téléphone debout : l'étiquette EXIF « tourner d'un quart de tour », à la place de l'en-tête JFIF.
    media_source(&banc, "couchee.jpg", "-f lavfi -i testsrc2=s=4032x3024 -frames:v 1");
    let [jpg, heic] = ["videos/couchee.jpg", "videos/debout.heic"].map(|nom| banc.chemin(nom));
    let octets = fs::read(&jpg).unwrap();
    let apres = if octets[2..4] == [0xff, 0xe0] { 4 + usize::from(u16::from_be_bytes([octets[4], octets[5]])) } else { 2 };
    let exif = b"\xff\xe1\0\x22Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    fs::write(&jpg, [&octets[..2], exif, &octets[apres..]].concat()).unwrap();
    assert!(std::process::Command::new("/usr/bin/sips").args(["-s", "format", "heic"]).arg(jpg).arg("--out").arg(heic).output().unwrap().status.success());
    assert_eq!(taille("debout.heic"), (Some(3024), Some(4032)));
}

#[test]
fn une_image_geante_est_refusee_avant_de_la_convertir() {
    let banc = banc(programmes());
    let geante = media_source(&banc, "geante.png", "-f lavfi -i color=red:s=8000x8000 -frames:v 1");
    assert_eq!(banc.fait(&geante, convertir("jpg")).unwrap_err(), "Cette image est trop grande pour être convertie ici : 60 millions de points au plus.");
}
