//! Les vidéos telles qu'elles arrivent : caméra, téléphone, montage, web. L'image passe d'un fichier à l'autre sans y toucher.
use super::plateau::FFPROBE;
use super::studio::{ecouter, instant_du_pic, partie, piste, Studio};
use super::*;
use regie_formats::{Partie, Volume};
use std::process::Command;

fn sonder(chemin: &Path, champ: &str) -> String {
    let lu = Command::new(FFPROBE).args(["-v", "error", "-select_streams", "v:0", "-show_entries", champ, "-of", "csv=p=0"]).arg(chemin).output().unwrap().stdout;
    String::from_utf8(lu).unwrap().trim().to_owned()
}

/// Une image, un son très bas, et un coup dans ce son à 1,5 s.
const DEPART: &str = "-f lavfi -i testsrc2=s=160x90:r=25:d=4 -f lavfi -i aevalsrc=exprs='if(eq(n\\,72000)\\,0.9\\,0.0005*sin(n/20))':s=48000:d=4";

#[test]
#[cfg_attr(windows, ignore = "le FFmpeg livré lit ces formats, il ne sait pas les fabriquer")]
fn chaque_format_garde_son_image_et_l_instant_de_sa_voix() {
    let mut studio = Studio::nouveau();
    let doux = studio.morceau("doux", "sine=f=300:r=48000:d=9");
    let pistes = [piste(vec![Partie { volume: Volume::Constant(-26.0), ..partie(&doux, 0.0) }])];
    let x264 = "-c:v libx264 -preset ultrafast -pix_fmt yuv420p";
    let telephone = studio.fabriquer("telephone.mov", &format!("{DEPART} -c:v libx265 -preset ultrafast -x265-params log-level=none -tag:v hev1 -pix_fmt yuv420p -c:a aac"));
    let camera = studio.fabriquer("camera.mts", &format!("{DEPART} {x264} -bf 2 -c:a ac3 -f mpegts"));
    let web = studio.fabriquer("web.webm", &format!("{DEPART} -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -c:a libopus"));
    let montage = studio.fabriquer("montage.mkv", &format!("{DEPART} {x264} -bf 2 -c:a pcm_s16le"));
    let couchee = studio.fabriquer("couchee.mp4", &format!("-display_rotation 90 -i {} -c:v copy -c:a aac", montage.display()));
    for video in [telephone, camera, web, montage, couchee] {
        let nom = video.file_name().unwrap().to_str().unwrap().to_owned();
        let (posee, finale) = studio.poser(&video, &pistes).unwrap_or_else(|e| unreachable!("{nom} : {}", e.message));
        let entendu = instant_du_pic(&ecouter(&finale));
        eprintln!("{nom} : {:.3} s, coup à {entendu:.3} s, {:.2} LUFS", posee.duree_s, posee.lufs);
        assert!((entendu - 1.5).abs() < 0.08, "{nom} : {entendu}");
        assert!((posee.duree_s - 4.0).abs() < 0.05, "{nom} : {}", posee.duree_s);
        assert_eq!(sonder(&finale, "stream_side_data=rotation"), sonder(&video, "stream_side_data=rotation"), "{nom}");
        if nom.starts_with("telephone") {
            assert_eq!(sonder(&finale, "stream=codec_tag_string"), "hvc1");
        }
    }
    // Du ProRes ne va pas dans un MP4 : c'est dit, avec ce qu'il faut faire.
    let master = studio.fabriquer("master.mov", &format!("{DEPART} -c:v prores_ks -profile:v 0 -c:a pcm_s16le"));
    studio.refuse(&master, &pistes, "L'image de cette vidéo ne se range pas dans un fichier MP4 sans être recompressée. Exporte-la en H.264 ou en HEVC, puis recommence.");
}

#[test]
fn une_video_coupee_sans_recompression_garde_sa_duree_visible() {
    let mut studio = Studio::nouveau();
    let doux = studio.morceau("doux", "sine=f=300:r=48000:d=9");
    let source = studio.fabriquer("source.mp4", &format!("{DEPART} -c:v libx264 -preset ultrafast -g 25 -bf 2 -pix_fmt yuv420p -c:a aac"));
    // Coupée entre deux images entières : le début reste dans le fichier, caché par une consigne de lecture.
    let coupee = studio.fabriquer("coupee.mp4", &format!("-ss 0.6 -i {} -c copy", source.display()));
    let (posee, finale) = studio.poser(&coupee, &[piste(vec![Partie { volume: Volume::Constant(-26.0), ..partie(&doux, 0.0) }])]).unwrap();
    let (avant, apres) = (instant_du_pic(&ecouter(&coupee)), instant_du_pic(&ecouter(&finale)));
    eprintln!("coupée : {:.3} s ; image {} puis {} ; coup à {avant:.3} puis {apres:.3} s", posee.duree_s, sonder(&coupee, "stream=start_time,duration"), sonder(&finale, "stream=start_time,duration"));
    assert!((avant - apres).abs() < 0.08);
}
