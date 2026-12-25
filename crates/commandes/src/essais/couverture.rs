//! La couverture d'après chaque départ, chaque format et chaque sens de photo, relue point par point.
use super::fabrique::tube;
use super::studio::Studio;
use super::*;
use crate::couverture::{fabriquer, Depart};
use regie_formats::CodeErreur;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;

const FFMPEG: &str = "/opt/homebrew/bin/ffmpeg";
static JAMAIS: AtomicBool = AtomicBool::new(false);
const PAS_UNE_IMAGE: &str = "Ce fichier n'est pas une image JPEG, PNG ou WebP lisible.";
/// 60×40, rouge, le coin haut gauche bleu.
const WEBP: &str = "5249464632000000574542505650384c260000002f3bc009000f10c34f304953edff9307f31ffe802c182483fc2d3398417744ff2319f417ce01";
/// 8×8, la moitié gauche transparente, la droite verte.
const WEBP_TRANSPARENT: &str = "524946461e000000574542505650384c110000002f07c001100f30c811f31f8cc247f43f0000";

fn octets(hexa: &str) -> Vec<u8> {
    hexa.as_bytes().as_chunks::<2>().0.iter().map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect()
}

/// Le JPEG relu en entier : sa taille, et la couleur d'un point.
struct Relue {
    taille: (usize, usize),
    points: Vec<u8>,
}

impl Relue {
    fn nouvelle(jpeg: &[u8]) -> Self {
        assert!(jpeg.starts_with(&[0xff, 0xd8]) && jpeg.ends_with(&[0xff, 0xd9]));
        // Ni la position GPS ni l'appareil de la photo de départ ne partent avec la couverture.
        assert!(!jpeg.windows(4).any(|o| o == b"Exif"));
        let mut programme = Command::new(FFMPEG).args(["-v", "error", "-f", "jpeg_pipe", "-i", "pipe:0", "-c:v", "ppm", "-f", "image2pipe", "pipe:1"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut entree = programme.stdin.take().unwrap();
        let (donnes, lus) = std::thread::scope(|fils| {
            let donnes = fils.spawn(move || entree.write_all(jpeg));
            (donnes.join().unwrap(), programme.wait_with_output().unwrap().stdout)
        });
        donnes.unwrap();
        let fins: Vec<usize> = lus.iter().enumerate().filter(|(_, o)| **o == b'\n').map(|(i, _)| i).take(3).collect();
        let taille = std::str::from_utf8(&lus[fins[0] + 1..fins[1]]).unwrap().split_once(' ').unwrap();
        Self { taille: (taille.0.parse().unwrap(), taille.1.parse().unwrap()), points: lus[fins[2] + 1..].to_vec() }
    }

    /// `x` et `y` : de 0 à 1.
    fn couleur(&self, x: f64, y: f64) -> [u8; 3] {
        let place = |part: f64, taille: usize| ((part * taille as f64) as usize).min(taille - 1);
        let ici = (place(y, self.taille.1) * self.taille.0 + place(x, self.taille.0)) * 3;
        [self.points[ici], self.points[ici + 1], self.points[ici + 2]]
    }

    fn assert_couleur(&self, (x, y): (f64, f64), voulue: [u8; 3], tolerance: u8) {
        let lue = self.couleur(x, y);
        assert!(lue.iter().zip(voulue).all(|(l, v)| l.abs_diff(v) <= tolerance), "{lue:?} au lieu de {voulue:?} en {x}, {y}");
    }
}

const ROUGE: [u8; 3] = [255, 0, 0];
const BLEU: [u8; 3] = [0, 0, 255];

fn tirer(studio: &Studio, video: &Path, depart: Depart<'_>) -> Result<Relue, Erreur> {
    fabriquer(&studio.programmes, video, &depart, &JAMAIS).map(|jpeg| Relue::nouvelle(&jpeg))
}

fn refus(studio: &Studio, video: &Path, depart: Depart<'_>) -> String {
    tirer(studio, video, depart).map(|_| ()).unwrap_err().message
}

/// Le sens de la photo, tel que l'écrit un téléphone.
fn exif(sens: u16) -> Vec<u8> {
    [&b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0"[..], &sens.to_le_bytes(), &[0; 6]].concat()
}

fn crc(octets: &[u8]) -> u32 {
    !octets.iter().fold(u32::MAX, |somme, octet| (0..8).fold(somme ^ u32::from(*octet), |s, _| if s & 1 == 1 { (s >> 1) ^ 0xedb8_8320 } else { s >> 1 }))
}

fn morceau_png(nom: &[u8; 4], contenu: &[u8]) -> Vec<u8> {
    let corps = [nom, contenu].concat();
    [&(contenu.len() as u32).to_be_bytes()[..], &corps, &crc(&corps).to_be_bytes()].concat()
}

fn webp_etendu(largeur: u32, hauteur: u32, suite: &[u8]) -> Vec<u8> {
    let corps = [&b"WEBPVP8X\x0a\0\0\0\x08\0\0\0"[..], &(largeur - 1).to_le_bytes()[..3], &(hauteur - 1).to_le_bytes()[..3], suite].concat();
    [&b"RIFF"[..], &(corps.len() as u32).to_le_bytes(), &corps].concat()
}

fn tourner(image: &[u8], sens: u16) -> Vec<u8> {
    let exif = exif(sens);
    match image[0] {
        0xff => [&image[..2], &[0xff, 0xe1], &(exif.len() as u16 + 8).to_be_bytes(), b"Exif\0\0", &exif, &image[2..]].concat(),
        0x89 => [&image[..33], &morceau_png(b"eXIf", &exif), &image[33..]].concat(),
        _ => webp_etendu(60, 40, &[&image[12..], b"EXIF", &(exif.len() as u32).to_le_bytes(), &exif].concat()),
    }
}

#[test]
fn chaque_format_dans_chaque_sens_se_montre_droit() {
    let studio = Studio::nouveau();
    let photo = "-f lavfi -i color=red:s=60x40,format=rgb24,drawbox=w=20:h=14:c=blue:t=fill -frames:v 1";
    let formats = [fs::read(studio.fabriquer("photo.jpg", &format!("{photo} -pix_fmt yuvj444p -q:v 2"))).unwrap(), fs::read(studio.fabriquer("photo.png", photo)).unwrap(), octets(WEBP)];
    let (couchee, debout) = (studio.fabriquer("couchee.mp4", "-f lavfi -i color=gray:s=600x400:d=0.2"), studio.fabriquer("debout.mp4", "-f lavfi -i color=gray:s=400x600:d=0.2"));
    let (gauche, droite, haut, bas) = (0.1, 0.9, 0.1, 0.9);
    for (rang, image) in formats.iter().enumerate() {
        for (sens, coin) in [(1, (gauche, haut)), (2, (droite, haut)), (3, (droite, bas)), (4, (gauche, bas)), (5, (gauche, haut)), (6, (droite, haut)), (7, (droite, bas)), (8, (gauche, bas))] {
            // Le nom ment : seul le contenu compte.
            let place = studio.banc.chemin("videos/photo.txt");
            fs::write(&place, tourner(image, sens)).unwrap();
            let (video, taille) = if sens < 5 { (&couchee, (60, 40)) } else { (&debout, (40, 60)) };
            let relue = tirer(&studio, video, Depart::Image(&place)).unwrap();
            assert_eq!(relue.taille, taille, "format {rang}, sens {sens}");
            relue.assert_couleur(coin, BLEU, 12);
            for autre in [(gauche, haut), (droite, haut), (gauche, bas), (droite, bas)].into_iter().filter(|c| *c != coin) {
                relue.assert_couleur(autre, ROUGE, 12);
            }
        }
    }
}

#[test]
fn une_image_du_meme_rapport_n_est_ni_recadree_ni_agrandie_et_les_autres_ont_un_fond() {
    let studio = Studio::nouveau();
    let video = studio.fabriquer("film.mp4", "-f lavfi -i color=gray:s=360x640:d=0.2");
    // Verte sur le bord, rouge au milieu : un recadrage ferait disparaître le bord.
    let image = |nom: &str, taille: &str| studio.fabriquer(nom, &format!("-f lavfi -i color=red:s={taille},format=rgb24,drawbox=c=0x00c800:t=iw/10 -frames:v 1"));
    let vert = [0, 200, 0];
    for (nom, taille, rendue) in [("pareille.png", "180x320", (180, 320)), ("grande.png", "1080x1920", (360, 640)), ("presque.png", "1081x1920", (360, 640))] {
        let relue = tirer(&studio, &video, Depart::Image(&image(nom, taille))).unwrap();
        assert_eq!(relue.taille, rendue, "{nom}");
        relue.assert_couleur((0.02, 0.5), vert, 25);
        relue.assert_couleur((0.5, 0.01), vert, 25);
        relue.assert_couleur((0.5, 0.5), ROUGE, 12);
    }
    let large = tirer(&studio, &video, Depart::Image(&image("large.png", "400x300"))).unwrap();
    assert_eq!(large.taille, (360, 640));
    // Entière au centre : ses deux bords verts y sont. Au-dessus et au-dessous, le flou de son milieu rouge, jamais du noir.
    large.assert_couleur((0.02, 0.5), vert, 25);
    large.assert_couleur((0.98, 0.5), vert, 25);
    large.assert_couleur((0.5, 0.5), ROUGE, 12);
    for y in [0.02, 0.15, 0.85, 0.98] {
        let [r, v, b] = large.couleur(0.5, y);
        assert!(r.max(v) > 90 && b < 60, "{:?} à {y}", [r, v, b]);
    }
    // Un fil d'un point de haut ne fait pas exploser l'agrandissement.
    assert_eq!(tirer(&studio, &video, Depart::Image(&studio.fabriquer("fil.png", "-f lavfi -i color=red:s=9000x1 -frames:v 1"))).unwrap().taille, (360, 640));

    let immense = studio.fabriquer("immense.mp4", "-f lavfi -i color=gray:s=2560x5120:d=0.04 -preset ultrafast");
    assert_eq!(tirer(&studio, &immense, Depart::Image(&image("autre.png", "300x300"))).unwrap().taille, (2048, 4096));
    assert_eq!(tirer(&studio, &immense, Depart::Instant(0.0)).unwrap().taille, (2048, 4096));
    let podcast = studio.fabriquer("podcast.m4a", "-f lavfi -i sine=d=1 -c:a aac");
    assert_eq!(tirer(&studio, &podcast, Depart::Image(&image("plate.png", "400x300"))).unwrap().taille, (1080, 1080));
}

#[test]
fn la_transparence_devient_blanche() {
    let studio = Studio::nouveau();
    let video = studio.fabriquer("film.mp4", "-f lavfi -i color=gray:s=320x320:d=0.2");
    let png = studio.fabriquer("logo.png", "-f lavfi -i color=black@0:s=64x64,format=rgba,drawbox=x=32:w=32:h=64:c=0x00c800:t=fill:replace=1 -frames:v 1");
    let webp = studio.banc.chemin("videos/logo.webp");
    fs::write(&webp, octets(WEBP_TRANSPARENT)).unwrap();
    for image in [png, webp] {
        let relue = tirer(&studio, &video, Depart::Image(&image)).unwrap();
        relue.assert_couleur((0.1, 0.5), [255; 3], 12);
        relue.assert_couleur((0.9, 0.5), [0, 200, 0], 12);
    }
}

#[test]
fn trop_de_points_se_refuse_sans_rien_decoder() {
    let mut studio = Studio::nouveau();
    let video = studio.fabriquer("film.mp4", "-f lavfi -i color=gray:s=320x320:d=0.2");
    let cote = 10_000_u32;
    let entete = [&cote.to_be_bytes()[..], &cote.to_be_bytes(), &[8, 2, 0, 0, 0]].concat();
    let images = [
        [&b"\x89PNG\r\n\x1a\n"[..], &morceau_png(b"IHDR", &entete), &morceau_png(b"IDAT", &[0; 64])].concat(),
        // Une vignette ordinaire dans un commentaire, puis la vraie taille.
        [&[0xff, 0xd8, 0xff, 0xe1, 0, 12, 0xff, 0xc0, 0, 17, 8, 0, 9, 0, 9, 3][..], &[0xff, 0xc2, 0, 17, 8, 0x27, 0x10, 0x27, 0x10, 3], &[0; 40]].concat(),
        webp_etendu(cote, cote, &octets(WEBP)[12..]),
    ];
    // Un programme d'image qui note qu'on l'a appelé : il ne doit jamais l'être.
    let appele = studio.banc.chemin("appele");
    #[cfg(unix)]
    {
        studio.programmes.ffmpeg = Some(super::plateau::script(&studio.banc.chemin("ffmpeg"), &format!("echo oui > '{}'", appele.display())));
    }
    let place = studio.banc.chemin("videos/geante");
    for image in images {
        fs::write(&place, image).unwrap();
        assert_eq!(refus(&studio, &video, Depart::Image(&place)), "Cette image a trop de points : 60 millions au plus.");
    }
    assert!(!appele.exists());
    // L'en-tête annonce une petite image, le contenu en porte une énorme : refusée quand même, sans la mettre en mémoire.
    studio.programmes = super::plateau::programmes();
    let menteuse = studio.fabriquer("menteuse.png", "-f lavfi -i color=red:s=9000x9000 -frames:v 1");
    let vrai = fs::read(menteuse).unwrap();
    fs::write(&place, [&vrai[..8], &morceau_png(b"IHDR", &[&60_u32.to_be_bytes()[..], &40_u32.to_be_bytes(), &[8, 2, 0, 0, 0]].concat()), &vrai[8..]].concat()).unwrap();
    let rendu = tirer(&studio, &video, Depart::Image(&place)).map(|r| r.taille);
    assert!(rendu.as_ref().is_ok_and(|t| *t == (320, 320)) || rendu.is_err_and(|e| e.message == PAS_UNE_IMAGE));
}

#[test]
fn ce_qui_n_est_pas_une_image_lisible_se_dit() {
    let studio = Studio::nouveau();
    let video = studio.fabriquer("film.mp4", "-f lavfi -i color=gray:s=320x320:d=0.2");
    let place = studio.banc.chemin("videos/photo.png");
    let jpeg = fs::read(studio.fabriquer("photo.jpg", "-f lavfi -i testsrc2=s=60x40 -frames:v 1")).unwrap();
    let boucle: Vec<u8> = [0xff, 0xd8].into_iter().chain([0xff, 0xe0, 0, 2].into_iter().cycle().take(400_000)).collect();
    for contenu in [&b""[..], b"du texte", b"\x89PNG\r\n\x1a\n", b"GIF89a\x01\0\x01\0", &jpeg[..200], b"RIFF\x10\0\0\0WEBPVP8 ", &[0xff, 0xd8, 0xff, 0xe0, 0, 0], &boucle, b"ffconcat version 1.0\nfile film.mp4\n"] {
        fs::write(&place, contenu).unwrap();
        assert_eq!(refus(&studio, &video, Depart::Image(&place)), PAS_UNE_IMAGE, "{:?}", &contenu[..contenu.len().min(20)]);
    }
    let absente = tirer(&studio, &video, Depart::Image(&studio.banc.chemin("videos/absente.png"))).map(|_| ()).unwrap_err();
    assert_eq!((absente.code, absente.message), (CodeErreur::Introuvable, crate::erreurs::fichier_introuvable().message));
    assert_eq!(tirer(&studio, &studio.banc.chemin("videos/absente.mp4"), Depart::Instant(0.0)).map(|_| ()).unwrap_err().code, CodeErreur::Introuvable);
    #[cfg(unix)]
    {
        let tuyau = studio.banc.chemin("videos/tube.png");
        tube(&tuyau);
        assert_eq!(tirer(&studio, &video, Depart::Image(&tuyau)).map(|_| ()).unwrap_err().code, CodeErreur::Introuvable);
    }
    let arrete = AtomicBool::new(true);
    assert_eq!(fabriquer(&studio.programmes, &video, &Depart::Instant(0.0), &arrete).unwrap_err().code, CodeErreur::Arrete);
}

#[test]
fn un_instant_donne_exactement_l_image_qu_on_y_voit() {
    let studio = Studio::nouveau();
    // L'image de rang n a la lumière 20 + 4n, sur l'échelle d'une vidéo (16 pour le noir, 235 pour le blanc) : elle dit son rang.
    let gris = "format=yuv420p,geq=lum=20+4*N:cb=128:cr=128";
    let x264 = "-c:v libx264 -preset ultrafast -bf 2 -qp 4";
    let film = studio.fabriquer("film.mp4", &format!("-f lavfi -i color=s=64x64:r=10:d=5,{gris} -f lavfi -i sine=d=7 {x264} -c:a aac"));
    let camera = studio.fabriquer("camera.mts", &format!("-i {} -c:v copy -c:a ac3 -f mpegts", film.display()));
    // Une image toutes les 1,5 s : entre deux, c'est la précédente qu'on voit.
    let ecran = studio.fabriquer("ecran.mp4", &format!("-f lavfi -i color=s=64x64:r=2/3:d=9,{gris} {x264}"));
    let coupee = studio.fabriquer("coupee.mp4", &format!("-ss 0.6 -i {} -c copy", film.display()));
    let rang = |video: &Path, instant_s: f64| {
        let [r, v, b] = tirer(&studio, video, Depart::Instant(instant_s)).unwrap_or_else(|e| unreachable!("{} à {instant_s} s : {}", video.display(), e.message)).couleur(0.5, 0.5);
        assert!(r.abs_diff(v) < 4 && v.abs_diff(b) < 4);
        ((f64::from(v) * 219.0 / 255.0 + 16.0 - 20.0) / 4.0).round() as i64
    };
    for (instant_s, attendu) in [(0.0, 0), (0.05, 0), (0.1, 1), (1.27, 12), (2.0, 20), (4.95, 49), (6.8, 49)] {
        // Celle-ci commence par 6 ms de son sans image : son image change juste après la seconde ronde.
        assert_eq!((rang(&film, instant_s), rang(&camera, instant_s + 0.02)), (attendu, attendu), "à {instant_s} s");
    }
    for (instant_s, attendu) in [(0.0, 0), (1.4, 0), (1.5, 1), (4.4, 2), (8.9, 5)] {
        assert_eq!(rang(&ecran, instant_s), attendu, "à {instant_s} s");
    }
    assert_eq!((rang(&coupee, 0.0), rang(&coupee, 1.0)), (6, 16));
    // Une caméra n'écrit pas d'index : FFmpeg s'y place entre deux images entières.
    let longue = studio.fabriquer("longue.mts", &format!("-f lavfi -i color=s=64x64:r=2:d=25,{gris} {x264} -g 8 -f mpegts"));
    assert_eq!((rang(&longue, 1.1), rang(&longue, 13.6), rang(&longue, 21.7)), (2, 27, 43));

    for apres in [7.5, f64::NAN, -1.0] {
        assert_eq!(refus(&studio, &film, Depart::Instant(apres)), "Cet instant est après la fin de la vidéo. Choisis-en un avant.");
    }
    let podcast = studio.fabriquer("podcast.m4a", "-f lavfi -i sine=d=1 -c:a aac");
    assert_eq!(refus(&studio, &podcast, Depart::Instant(0.5)), "Ce son n'a pas d'image. Choisis un fichier image pour sa couverture.");
}

#[test]
fn les_couleurs_et_la_forme_de_la_video_sont_gardees() {
    let studio = Studio::nouveau();
    let film = studio.fabriquer("film.mp4", "-f lavfi -i color=c=0xC83214:s=320x240:d=0.2,format=gbrp,scale=out_color_matrix=bt709:out_range=limited,format=yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:v libx264 -qp 4");
    tirer(&studio, &film, Depart::Instant(0.0)).unwrap().assert_couleur((0.5, 0.5), [200, 50, 20], 6);
    // Des points deux fois plus larges que hauts : la couverture a la forme vue à l'écran.
    let etiree = studio.fabriquer("etiree.mp4", "-f lavfi -i color=red:s=320x240:d=0.2,setsar=2 -c:v libx264");
    assert_eq!(tirer(&studio, &etiree, Depart::Instant(0.0)).unwrap().taille, (640, 240));
    let telephone = studio.fabriquer("telephone.mp4", &format!("-display_rotation 90 -i {} -c copy", film.display()));
    assert_eq!(tirer(&studio, &telephone, Depart::Instant(0.0)).unwrap().taille, (240, 320));
}
