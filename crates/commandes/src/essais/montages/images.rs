//! Ce que les copies d'un montage valent : taille et sens, instants, couleurs, son et niveaux.
use super::preparer::{image, Atelier, APLATS};
use super::*;
use crate::essais::plateau::{fabriquer, programmes};
use crate::montages::{lisible, Lisible};
use std::process::Command;
use std::sync::atomic::AtomicBool;

fn point((points, large, _): &(Vec<u8>, usize, usize), x: usize, y: usize) -> [u8; 3] {
    points[(y * large + x) * 3..][..3].try_into().unwrap()
}

/// Les instants des images, en secondes.
fn instants(chemin: &std::path::Path) -> Vec<f64> {
    let dit = Command::new("ffprobe").args(["-v", "error", "-select_streams", "v:0", "-show_entries", "frame=pts_time", "-of", "csv=p=0"]).arg(chemin).output().unwrap();
    String::from_utf8(dit.stdout).unwrap().lines().filter_map(|l| l.trim_end_matches(',').parse().ok()).collect()
}

/// Les trames d'un WAV que Régie a écrit : après ses 44 octets d'en-tête, deux voies de 16 bits.
fn trames(chemin: &std::path::Path) -> Vec<i16> {
    let octets = std::fs::read(chemin).unwrap();
    assert_eq!((&octets[..4], u32::from_le_bytes(octets[40..44].try_into().unwrap()) as usize), (&b"RIFF"[..], octets.len() - 44));
    octets[44..].as_chunks::<4>().0.iter().map(|t| i16::from_le_bytes([t[0], t[1]])).collect()
}

#[test]
fn une_video_tournee_sort_debout_et_reduite_a_540_de_petit_cote() {
    let atelier = Atelier::neuf(programmes());
    // Rouge à gauche, bleu à droite, puis l'ordre de la tourner d'un quart.
    let couchee = atelier.dossier.path().join("couchee.mp4");
    fabriquer(&couchee, "-f lavfi -i color=red:s=320x640:r=5:d=1 -f lavfi -i color=blue:s=320x640:r=5:d=1 -filter_complex hstack -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    atelier.ajouter("petite", "petite.mp4", Genre::Video, &format!("-display_rotation 90 -i {} -c copy", couchee.display()));
    atelier.ajouter("grande", "grande.mp4", Genre::Video, "-f lavfi -i color=red:s=1920x1080:r=5:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let vu = atelier.preparer();
    let mesures = &vu.montage.medias[1].mesures;
    assert_eq!((mesures.largeur, mesures.hauteur), (Some(640), Some(640)));
    let legere = image(&atelier.chemin(&atelier.media(&vu, "petite").legere));
    let voulue = image(&atelier.scene.banc.chemin("videos/film/petite.mp4"));
    assert_eq!((legere.1, legere.2), (540, 540));
    for (x, y) in [(270, 100), (270, 440)] {
        let (lu, attendu) = (point(&legere, x, y), point(&voulue, x * voulue.1 / 540, y * voulue.2 / 540));
        assert!(lu.iter().zip(attendu).all(|(a, b)| a.abs_diff(b) < 40), "{x},{y} : {lu:?} et {attendu:?}");
    }
    assert_ne!(point(&legere, 270, 100), point(&legere, 270, 440));
    let grande = image(&atelier.chemin(&atelier.media(&vu, "grande").legere));
    assert_eq!((grande.1, grande.2), (960, 540));
}

#[test]
fn une_cadence_irreguliere_garde_ses_instants() {
    let atelier = Atelier::neuf(programmes());
    atelier.ajouter("saccade", "saccade.mp4", Genre::Video, "-f lavfi -i testsrc2=s=128x128:r=1000:d=0.2 -vf select=eq(n\\,0)+eq(n\\,33)+eq(n\\,100)+eq(n\\,150) -fps_mode passthrough -c:v libx264 -preset ultrafast -pix_fmt yuv420p -bf 0");
    let vu = atelier.preparer();
    let depart = instants(&atelier.scene.banc.chemin("videos/film/saccade.mp4"));
    let legere = instants(&atelier.chemin(&atelier.media(&vu, "saccade").legere));
    assert_eq!(depart, [0.0, 0.033, 0.1, 0.15]);
    assert!(legere.len() == depart.len() && legere.iter().zip(&depart).all(|(a, b)| (a - b).abs() < 0.001), "{legere:?}");
}

#[test]
fn le_hlg_se_convertit_avec_la_table_le_sdr_se_lit_tel_quel_et_le_prores_se_copie() {
    let atelier = Atelier::neuf(programmes());
    atelier.ajouter("sdr", "sdr.mp4", Genre::Video, "aplats bt709");
    atelier.preparer();
    assert!(atelier.copies().iter().all(|(nom, _)| !nom.ends_with(".cube")));
    atelier.ajouter("hlg", "hlg.mp4", Genre::Video, "aplats arib-std-b67");
    atelier.ajouter("prores", "prores.mov", Genre::Video, "-f lavfi -i testsrc2=s=320x180:r=5:d=1 -c:v prores_ks");
    let vu = atelier.preparer();
    for id in ["hlg", "prores"] {
        assert!(atelier.chemin(&atelier.media(&vu, id).original).starts_with(&atelier.scene.banc.regie.medias.copies.dossier), "{id}");
    }
    assert!(!atelier.chemin(&atelier.media(&vu, "sdr").original).starts_with(&atelier.scene.banc.regie.medias.copies.dossier));
    for adresse in [atelier.media(&vu, "hlg").legere, atelier.media(&vu, "hlg").original] {
        let rendu = image(&atelier.chemin(&adresse));
        for (rang, (_, voulu)) in APLATS.iter().enumerate() {
            let lu = point(&rendu, rang * 60 + 30, 180);
            assert!(lu.iter().zip(voulu).all(|(a, b)| a.abs_diff(*b) <= 2), "aplat {rang} : {lu:?} au lieu de {voulu:?}");
        }
    }
}

#[test]
fn le_wav_commence_avec_le_media_dure_comme_lui_et_suit_la_vitesse() {
    let atelier = Atelier::neuf(programmes());
    atelier.ajouter("tard", "tard.mp4", Genre::Video, "-f lavfi -i color=red:s=64x64:r=10:d=3 -itsoffset 0.5 -f lavfi -i sine=d=2.5 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a pcm_s16le -f mov");
    atelier.scene.changer("ajouter", json!([poser_piste("p", "musique"), { "quoi": "poser_son", "piste": "p", "son": avec(partie("s", "tard"), json!({ "vitesse": 1.2 })) }])).unwrap();
    let vu = atelier.preparer();
    let lu = |vitesse: f64| {
        let son = vu.sons.iter().find(|s| s.media.as_str() == "tard" && s.vitesse == vitesse).unwrap();
        trames(&atelier.chemin(&Some(son.adresse.clone())))
    };
    let droit = lu(1.0);
    assert_eq!(droit.len(), 144_000);
    assert!(droit[..23_900].iter().all(|v| *v == 0) && droit[24_100..25_000].iter().any(|v| v.unsigned_abs() > 1_000));
    assert_eq!(lu(1.2).len(), 120_000);
}

#[test]
fn les_niveaux_sont_la_crete_en_demi_decibels_et_la_voix_s_y_trouve() {
    let atelier = Atelier::neuf(programmes());
    // À -12 dB de 0,5 à 1 s, muet avant et après.
    atelier.ajouter("dite", "dite.wav", Genre::Son, "-f lavfi -i aevalsrc=0.251189*sin(880*PI*t)*between(t\\,0.5\\,1):s=48000:d=1.5 -c:a pcm_s16le");
    atelier.scene.changer("ajouter", json!([poser_piste("p", "voix"), { "quoi": "poser_son", "piste": "p", "son": avec(partie("s", "dite"), json!({ "volume": 0.0 })) }])).unwrap();
    atelier.scene.changer("volume", json!([{ "quoi": "plans_muets", "muets": true }])).unwrap();
    let vu = atelier.preparer();
    let son = vu.sons.iter().find(|s| s.media.as_str() == "dite").unwrap();
    let niveaux = std::fs::read(atelier.chemin(&Some(son.niveaux.clone()))).unwrap();
    assert_eq!(niveaux.len(), 150);
    assert!(niveaux[60..90].iter().all(|n| n.abs_diff(24) <= 1), "{:?}", &niveaux[60..90]);
    assert!(niveaux[..49].iter().chain(&niveaux[101..]).all(|n| *n == 255), "{niveaux:?}");
    assert_eq!(vu.voix, [(0.5, 1.0)]);
}

#[test]
fn la_page_ne_lit_tel_quel_que_le_h264_ordinaire_et_le_hevc_sur_mac() {
    let dossier = tempfile::tempdir().unwrap();
    // (nom, encodeur et couleurs, ailleurs, sur Mac)
    let cas = [
        ("a.mp4", "-c:v libx264 -pix_fmt yuv420p", true, true),
        ("b.mp4", "-vf setparams=color_trc=arib-std-b67 -c:v libx264 -pix_fmt yuv420p", false, false),
        ("c.mp4", "-c:v libx264 -pix_fmt yuv444p", false, false),
        ("d.mp4", "-c:v libx265 -x265-params log-level=none -pix_fmt yuv420p", false, true),
        ("e.mkv", "-c:v libx264 -pix_fmt yuv420p", false, false),
        ("tardive.mp4", "-c:v libx264 -pix_fmt yuv420p -output_ts_offset 0.5", false, false),
    ];
    for (nom, encodage, ailleurs, sur_mac) in cas {
        // Le FFmpeg livré, seul présent aux essais de Windows, lit le HEVC et ne sait pas le fabriquer.
        if cfg!(windows) && nom == "d.mp4" { continue }
        let sortie = dossier.path().join(nom);
        fabriquer(&sortie, &format!("-f lavfi -i testsrc2=s=64x64:r=5:d=0.4 {encodage}"));
        let sonde = crate::medias::sonde(&programmes(), &sortie, &AtomicBool::new(false)).unwrap();
        for (mac, voulu) in [(false, ailleurs), (true, sur_mac)] {
            assert_eq!(matches!(lisible(&sonde, mac), Lisible::Directement), voulu, "{nom}, Mac {mac}");
        }
    }
}
