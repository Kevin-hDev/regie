//! Ce qu'un petit fichier peut demander à FFmpeg reste borné : les points d'une image, et le poids de ce qui est écrit.
use super::outils::*;
use super::plateau::{fabriquer, programmes, script, FFMPEG};
use super::travaux::avec_un_film;
use super::*;
use regie_formats::EtatTravail;
use std::sync::atomic::AtomicBool;

const TROP_GROS: &str = "Le fichier fabriqué devenait bien plus gros que prévu, Régie ne l'a pas gardé. Exporte d'abord le fichier de départ avec un autre programme, puis recommence.";

#[test]
fn une_video_aux_images_geantes_ne_se_mesure_pas() {
    let dossier = tempfile::tempdir().unwrap();
    let film = dossier.path().join("geante.mp4");
    fabriquer(&film, "-f lavfi -i color=red:s=9000x7000:d=0.04 -frames:v 1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    assert!(crate::medias::mesurer(&programmes(), &film, &AtomicBool::new(false)).is_err());
}

/// FFmpeg garde en mémoire tout le silence qu'il met dans un trou du son : une heure lui prenait 2 Go. Ici 3 Mo par seconde :
/// le silence s'arrête à la borne, bien avant les cinq minutes demandées.
#[test]
fn un_son_qui_saute_ne_remplit_pas_la_memoire() {
    let dossier = tempfile::tempdir().unwrap();
    let (son, rendu) = (dossier.path().join("saut.wav"), dossier.path().join("rendu.wav"));
    fabriquer(&son, "-f lavfi -i sine=d=2:r=48000 -ac 2");
    let mut commande = programmes().ffmpeg().unwrap();
    commande.arg("-i").arg(&son).args(["-af", "aformat=dblp:48000:7.1,asetpts='if(gt(T,1),PTS+300*SR,PTS)',aresample=async=1:first_pts=0", "-ac", "1", "-ar", "8000"]).arg(&rendu);
    crate::programmes::executer(commande, std::time::Duration::from_secs(60), &AtomicBool::new(false), |_| {}).unwrap();
    let octets = fs::metadata(&rendu).unwrap().len();
    assert!(octets < 200 * 8_000 * 2, "{octets}");
}

/// Des points très larges font d'une petite image codée une image géante à refaire.
#[test]
fn une_video_aux_points_trop_etires_n_est_pas_refaite() {
    let banc = banc(programmes());
    let film = media_source(&banc, "large.mov", "-f lavfi -i testsrc2=s=640x360:r=25:d=1,setsar=300:max=1000 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    assert_eq!(banc.fait(&film, alleger("leger")).unwrap_err(), "Cette image est trop grande pour être convertie ici : 60 millions de points au plus.");
}

/// Un FFmpeg dont le fichier arrive à la taille maximale qu'on lui donne, comme quand il s'y arrête sans le dire.
fn jusqu_a_la_borne(dossier: &Path) -> Programmes {
    let lignes = format!("for a; do [ \"$p\" = -fs ] && borne=$a; p=$a; done\n{FFMPEG} \"$@\" || exit\n[ -z \"$borne\" ] || perl -e 'truncate $ARGV[0], $ARGV[1]' \"$p\" \"$borne\"");
    Programmes { ffmpeg: Some(script(&dossier.join("ffmpeg"), &lignes)), ..programmes() }
}

#[test]
fn un_fichier_arrive_a_sa_borne_est_refuse_et_efface() {
    let faux = tempfile::tempdir().unwrap();
    let banc = banc(jusqu_a_la_borne(faux.path()));
    let film = media_source(&banc, "clip.mov", BRUIT);
    let son = media_source(&banc, "voix.wav", "-f lavfi -i sine=d=1");
    let taille = json!({ "type": "alleger", "comment": { "type": "taille", "octets": 200_000 } });
    for (fichier, outil) in [(&film, alleger("fort")), (&film, convertir("wav")), (&son, convertir("mp3")), (&film, taille)] {
        assert_eq!(banc.fait(fichier, outil.clone()).unwrap_err(), TROP_GROS, "{outil}");
    }
    let restes: Vec<_> = fs::read_dir(banc.chemin("videos")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(restes.len(), 2, "{restes:?}");
}

#[test]
fn une_copie_de_lecture_arrivee_a_sa_borne_n_est_pas_gardee() {
    let faux = tempfile::tempdir().unwrap();
    let banc = avec_un_film(jusqu_a_la_borne(faux.path()));
    let travail = banc.preparer("lac", "lac/film.mp4").unwrap();
    assert_eq!(banc.fin(&travail.id), EtatTravail::Echec { message: TROP_GROS.into() });
    assert!(super::travaux::copies(&banc).is_empty());
}
