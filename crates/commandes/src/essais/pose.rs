//! La version finale telle qu'on l'entend : niveaux, hauteur, recollage, instants, et image intacte.
use super::studio::{db, ecouter, frequence, instant_du_pic, note, partie, piste, Studio};
use super::*;
use regie_formats::{Partie, Piste, PointVolume, Volume};
use std::process::Command;

const VOIX: &str = "sine=f=1000:r=48000,volume=2";

/// L'écart, en dB, entre la note du morceau et celle de la voix ; les deux sortent de `sine` avec la même force.
fn ecart(son: &[f32], frequence: f64, de_s: f64, a_s: f64) -> f64 {
    db(note(son, frequence, de_s, a_s) / note(son, 1000.0, de_s, a_s))
}

fn proche(mesure: f64, attendu: f64, tolerance: f64) {
    assert!((mesure - attendu).abs() < tolerance, "{mesure} au lieu de {attendu}, à {tolerance} près");
}

#[test]
fn un_son_connu_ressort_a_son_volume_au_debut_au_milieu_et_dans_un_fondu() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 10.0, VOIX);
    // En stéréo : la voix, elle, est en mono, et les deux doivent garder leur rapport comme à l'écoute.
    let note = studio.morceau("la", "sine=f=440:r=48000:d=20,volume=2,aformat=channel_layouts=mono,pan=stereo|c0=c0|c1=c0");
    let points = Volume::Points(vec![PointVolume { t: 0.0, db: -20.0 }, PointVolume { t: 4.0, db: -20.0 }, PointVolume { t: 5.0, db: -10.0 }]);
    let posee = Partie { volume: points, fondu_fin_s: 2.0, ..partie(&note, 0.0) };
    let (_, finale) = studio.poser(&video, &[piste(vec![posee])]).unwrap();
    let son = ecouter(&finale);
    proche(ecart(&son, 440.0, 0.1, 0.6), -20.0, 1.0);
    proche(ecart(&son, 440.0, 3.0, 3.5), -20.0, 1.0);
    proche(ecart(&son, 440.0, 6.0, 6.5), -10.0, 1.0);
    // Au milieu d'un fondu de deux secondes, il reste la moitié : 6 dB de moins.
    proche(ecart(&son, 440.0, 8.9, 9.1), -16.0, 1.0);
}

#[test]
fn a_neuf_dixiemes_la_hauteur_se_garde_ou_suit() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 6.0, VOIX);
    let note = studio.morceau("la", "sine=f=440:r=44100:d=8,volume=2");
    for (garder_hauteur, (min, max)) in [(true, (437.0, 443.0)), (false, (393.0, 399.0))] {
        let lente = Partie { vitesse: 0.9, garder_hauteur, ..partie(&note, 0.0) };
        let (_, finale) = studio.poser(&video, &[piste(vec![lente])]).unwrap();
        let entendue = frequence(&ecouter(&finale), (380.0, 460.0), 2.0, 4.0);
        eprintln!("440 Hz à 0,9, hauteur gardée {garder_hauteur} : {entendue} Hz");
        assert!((min..max).contains(&entendue), "{entendue}");
    }
}

#[test]
fn une_partie_coupee_en_deux_puis_recollee_ne_s_entend_pas() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 6.0, VOIX);
    let bruit = studio.morceau("bruit", "anoisesrc=c=pink:r=48000:d=12:seed=3:a=0.5");
    for (vitesse, garder_hauteur) in [(1.0, true), (0.87, true), (1.13, false)] {
        let base = Partie { vitesse, garder_hauteur, volume: Volume::Constant(-6.0), ..partie(&bruit, 0.5) };
        let gauche = Partie { duree_s: Some(2.2), ..base.clone() };
        let droite = Partie { id: nouvel_id(), debut_s: 2.7, depart_s: 2.2 * vitesse, ..base.clone() };
        let entiere = ecouter(&studio.poser(&video, &[piste(vec![base])]).unwrap().1);
        let recollee = ecouter(&studio.poser(&video, &[piste(vec![gauche, droite])]).unwrap().1);
        assert_eq!(entiere.len(), recollee.len());
        let plus_grand = entiere.iter().zip(&recollee).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        eprintln!("recollage à {vitesse} : {:.1} dB d'écart au plus", db(f64::from(plus_grand)));
        assert!(plus_grand < 0.001, "{plus_grand}");
    }
}

#[test]
fn ce_qui_est_pose_a_une_seconde_s_entend_a_cette_seconde() {
    let mut studio = Studio::nouveau();
    // La voix commence après l'image : le trou du début compte aussi.
    let voix = studio.fabriquer("voix.mov", "-f lavfi -i testsrc2=s=160x90:r=25:d=6 -itsoffset 1 -f lavfi -i aevalsrc=exprs='if(eq(n\\,24000)\\,0.9\\,0.0005*sin(n/20))':s=48000:d=4 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a pcm_s16le");
    let doux = studio.morceau("doux", "sine=f=300:r=48000:d=9,volume=0.05");
    let son = ecouter(&studio.poser(&voix, &[piste(vec![partie(&doux, 0.0)])]).unwrap().1);
    proche(instant_du_pic(&son), 1.5, 0.08);

    let video = studio.video("film.mov", 6.0, "sine=f=1000:r=48000,volume=0.1");
    let coup = studio.morceau("coup", "aevalsrc=exprs='if(eq(n\\,96000)\\,0.9\\,0)':s=48000:d=5");
    for (vitesse, garder_hauteur, tolerance) in [(1.0, true, 0.01), (0.8, false, 0.01), (0.8, true, 0.08)] {
        // Le coup est à 2 s du morceau ; parti de 0,8 s et posé à 1,2 s.
        let posee = Partie { depart_s: 0.8, vitesse, garder_hauteur, volume: Volume::Constant(10.0), ..partie(&coup, 1.2) };
        let son = ecouter(&studio.poser(&video, &[piste(vec![posee])]).unwrap().1);
        let entendu = instant_du_pic(&son);
        eprintln!("coup attendu à {:.4} s, entendu à {entendu:.4} s", 1.2 + 1.2 / vitesse);
        proche(entendu, 1.2 + 1.2 / vitesse, tolerance);
    }
}

/// L'empreinte de l'image et sa durée, par un autre chemin que celui de l'appli.
fn image(chemin: &Path) -> (Vec<u8>, f64) {
    let empreinte = Command::new("/opt/homebrew/bin/ffmpeg").args(["-v", "error", "-i"]).arg(chemin).args(["-map", "0:v:0", "-c", "copy", "-f", "md5", "-"]).output().unwrap().stdout;
    let duree = Command::new("/opt/homebrew/bin/ffprobe").args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=duration", "-of", "csv=p=0"]).arg(chemin).output().unwrap().stdout;
    (empreinte, String::from_utf8(duree).unwrap().trim().parse().unwrap())
}

#[test]
fn l_image_ne_bouge_pas_et_le_niveau_est_tenu_pour_trois_melanges() {
    let mut studio = Studio::nouveau();
    let musique = studio.morceau("musique", "anoisesrc=c=pink:r=48000:d=20:a=0.4,tremolo=f=2:d=0.8");
    let melanges: [(&str, &str, f64); 3] = [
        ("ordinaire", "anoisesrc=c=pink:r=48000:a=0.5,tremolo=f=4:d=0.9", -18.0),
        ("voix très basse", "anoisesrc=c=pink:r=48000:a=0.5,tremolo=f=4:d=0.9,volume=-45dB", -40.0),
        ("voix très forte", "anoisesrc=c=white:r=48000:a=1,volume=20dB,alimiter=limit=1:level=disabled", 10.0),
    ];
    for (nom, voix, volume) in melanges {
        let video = studio.video("film.mov", 7.0, voix);
        let (posee, finale) = studio.poser(&video, &[piste(vec![Partie { volume: Volume::Constant(volume), ..partie(&musique, 0.0) }])]).unwrap();
        let son = ecouter(&finale).len() as f64 / 48_000.0;
        eprintln!("{nom} : {:.2} LUFS, crête {:.2} dBTP, {son:.3} s de son", posee.lufs, posee.crete_db);
        let (avant, apres) = (image(&video), image(&finale));
        assert_eq!(avant.0, apres.0);
        proche(son, apres.1, 0.05);
        proche(posee.duree_s, 7.0, 0.05);
        proche(posee.lufs, -14.0, 0.5);
        assert!(posee.crete_db < -1.0);
        assert_eq!(posee.empreinte, crate::reperes::empreinte(&fs::read(&finale).unwrap()));
    }
    assert_eq!(studio.restes(), Vec::<String>::new());
}

#[test]
fn un_podcast_se_pose_aussi() {
    let mut studio = Studio::nouveau();
    let podcast = studio.fabriquer("podcast.mp3", &format!("-f lavfi -i {VOIX},atrim=end=5 -c:a libmp3lame"));
    let note = studio.morceau("la", "sine=f=440:r=48000:d=20,volume=2");
    let (posee, finale) = studio.poser(&podcast, &[piste(vec![Partie { volume: Volume::Constant(-12.0), ..partie(&note, 1.0) }])]).unwrap();
    let son = ecouter(&finale);
    proche(posee.duree_s, 5.0, 0.06);
    proche(son.len() as f64 / 48_000.0, posee.duree_s, 0.05);
    proche(ecart(&son, 440.0, 2.0, 3.0), -12.0, 1.0);
    assert!(ecart(&son, 440.0, 0.2, 0.8) < -50.0);
}

#[test]
fn deux_pistes_s_ajoutent_et_une_piste_coupee_ne_s_entend_pas() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 4.0, VOIX);
    let (la, mi) = (studio.morceau("la", "sine=f=440:r=48000:d=9,volume=2"), studio.morceau("mi", "sine=f=660:r=48000:d=9,volume=2"));
    let coupee = Piste { coupee: true, ..piste(vec![partie(&studio.morceau("si", "sine=f=2000:r=48000:d=9,volume=2"), 0.0)]) };
    let basse = |id: &Id, db: f64| piste(vec![Partie { volume: Volume::Constant(db), ..partie(id, 0.0) }]);
    let son = ecouter(&studio.poser(&video, &[basse(&la, -10.0), coupee, basse(&mi, -14.0)]).unwrap().1);
    proche(ecart(&son, 440.0, 1.0, 2.0), -10.0, 1.0);
    proche(ecart(&son, 660.0, 1.0, 2.0), -14.0, 1.0);
    assert!(ecart(&son, 2000.0, 1.0, 2.0) < -50.0);
}
