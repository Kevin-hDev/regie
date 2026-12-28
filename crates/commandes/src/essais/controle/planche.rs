//! La planche : des images réparties sur toute la vidéo, tirées une fois.
#[cfg(unix)]
use super::super::plateau::{ffmpeg_retenu, ffmpeg_sans_place};
use super::*;
use crate::couverture::taille;
use regie_formats::bornes::PLANCHE_IMAGES;
#[cfg(unix)]
use regie_formats::CodeErreur;
use regie_formats::ImagePlanche;

fn planche(banc: &Banc, id: &Id) -> Result<Vec<ImagePlanche>, Erreur> {
    match banc.agir(json!({ "type": "planche", "video": id }))? {
        Reponse::Planche(images) => Ok(images),
        autre => unreachable!("{autre:?}"),
    }
}

fn posee(programmes: Programmes, nom: &str) -> (Banc, Id) {
    let banc = Banc::avec(programmes);
    banc.poser(&format!("clips/lac/lac.{}", nom.rsplit_once('.').unwrap().1), film(nom), 1);
    banc.ajouter("clips", "dossier");
    let id = banc.vue("lac").id;
    (banc, id)
}

#[test]
fn les_images_couvrent_toute_la_video_et_ne_se_tirent_qu_une_fois() {
    let (banc, id) = posee(programmes(), "sain.mp4");
    let images = planche(&banc, &id).unwrap();
    assert_eq!(images.len(), PLANCHE_IMAGES);
    let attendus = (0..PLANCHE_IMAGES).map(|i| (i as f64 + 0.5) * 4.0 / PLANCHE_IMAGES as f64);
    assert!(images.iter().zip(attendus).all(|(image, voulu)| (image.instant_s - voulu).abs() < 0.02), "{images:?}");
    let chemins: Vec<PathBuf> = images.iter().map(|i| banc.regie.media(&i.adresse).unwrap()).collect();
    assert!(chemins.iter().all(|c| taille(c) == Some((360, 640))));
    // La couleur tourne : la première et la dernière ne montrent pas le même moment.
    assert_ne!(fs::read(&chemins[0]).unwrap(), fs::read(&chemins[PLANCHE_IMAGES - 1]).unwrap());
    let dates = || chemins.iter().map(|c| c.metadata().unwrap().modified().unwrap()).collect::<Vec<_>>();
    let avant = dates();
    assert_eq!(planche(&banc, &id).unwrap(), images);
    assert_eq!(dates(), avant);
    // Une autre version : d'autres images.
    banc.poser("clips/lac/lac.mp4", film("fige.mp4"), 2);
    assert!(planche(&banc, &id).unwrap().iter().all(|i| !chemins.contains(&banc.regie.media(&i.adresse).unwrap())));
}

#[test]
fn une_petite_video_n_est_pas_agrandie_et_un_son_seul_n_a_pas_d_image() {
    let (banc, id) = posee(programmes(), "son.m4a");
    assert_eq!(planche(&banc, &id).unwrap(), []);
    let dossier = tempfile::tempdir().unwrap();
    // Une seule image pour deux secondes de son, comme un podcast filmé en photo.
    let photo = dossier.path().join("photo.mp4");
    fabriquer(&photo, "-f lavfi -i color=red:s=128x72:r=25:d=0.04 -f lavfi -i sine=d=2 -c:v libx264 -pix_fmt yuv420p -c:a aac");
    banc.poser("clips/portrait/photo.mp4", fs::read(photo).unwrap(), 1);
    banc.relire();
    let images = planche(&banc, &banc.vue("portrait").id).unwrap();
    assert_eq!(images.len(), PLANCHE_IMAGES);
    assert!(images.iter().all(|i| taille(&banc.regie.media(&i.adresse).unwrap()) == Some((128, 72))));
}

/// Les images d'une version ne se gardent pas pour une autre.
#[cfg(unix)]
#[test]
fn changee_en_route_la_video_demande_une_autre_planche() {
    let dossier = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(dossier.path());
    let (banc, id) = posee(programmes, "sain.mp4");
    banc.au_calme();
    fs::write(&bloque, "").unwrap();
    fs::remove_file(&numero).unwrap();
    std::thread::scope(|fil| {
        let planche = fil.spawn(|| planche(&banc, &id));
        attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
        banc.poser("clips/lac/lac.mp4", film("fige.mp4"), 2);
        fs::remove_file(&bloque).unwrap();
        assert!(planche.join().unwrap().is_err());
    });
    assert_eq!(planche(&banc, &id).unwrap().len(), PLANCHE_IMAGES);
}

#[cfg(unix)]
#[test]
fn sans_video_ou_sans_programme_elle_dit_pourquoi() {
    let (mut banc, id) = posee(programmes(), "sain.mp4");
    fs::rename(banc.chemin("clips/lac/lac.mp4"), banc.chemin("lac.mp4")).unwrap();
    assert_eq!(planche(&banc, &id).unwrap_err().code, CodeErreur::Introuvable);
    fs::rename(banc.chemin("lac.mp4"), banc.chemin("clips/lac/lac.mp4")).unwrap();
    let dossier = tempfile::tempdir().unwrap();
    let (sans_place, _) = ffmpeg_sans_place(dossier.path());
    for (faux, attendu) in [(Programmes::default(), CodeErreur::ProgrammeAbsent), (sans_place, CodeErreur::Disque)] {
        banc.regie.fermer();
        banc.regie = ouvrir_avec(banc.dossier.path(), "ordi", faux);
        banc.ok(json!({ "type": "demarrage" }));
        assert_eq!(planche(&banc, &id).unwrap_err().code, attendu);
    }
}
