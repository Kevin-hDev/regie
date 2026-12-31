//! Un export jusqu'au bout : le fichier, son nom, ce que la fiche en garde, et ce qui n'a pas bougé.
use super::export_page::{COTES, FINI};
use super::preparer::Atelier;
use super::*;
use crate::essais::fabrique::attendre;
use crate::essais::plateau::{programmes, FFMPEG, FFPROBE};
use regie_formats::{ChoixMusique, EtatPose, EtatTravail, Evenement, GenreTravail, Role, Travail};
use std::process::Command;

/// Ce que FFprobe dit du fichier, paquets comptés.
pub(super) fn sonder(chemin: &Path) -> Value {
    let lu = Command::new(FFPROBE).args(["-v", "error", "-count_packets", "-show_streams", "-show_format", "-of", "json"]).arg(chemin).output().unwrap();
    assert!(lu.status.success());
    serde_json::from_slice(&lu.stdout).unwrap()
}

/// Niveau et crête, mesurés par FFmpeg sans passer par Régie.
pub(super) fn entendre(chemin: &Path) -> (f64, f64) {
    let lu = Command::new(FFMPEG).args(["-nostats", "-i"]).arg(chemin).args(["-af", "ebur128=peak=true", "-f", "null", "-"]).output().unwrap();
    let texte = String::from_utf8(lu.stderr).unwrap();
    let bilan = texte.rsplit_once("Summary:").unwrap().1;
    let lire = |nom: &str| bilan.split_once(nom).unwrap().1.split_whitespace().next().unwrap().parse().unwrap();
    (lire("I:"), lire("Peak:"))
}

/// Le fichier que les réseaux attendent : H.264 aux couleurs ordinaires et bien dites, AAC, prêt à se lire dès son début.
fn conforme(chemin: &Path, images: u32) {
    let vu = sonder(chemin);
    let flux = |genre: &str| vu["streams"].as_array().unwrap().iter().filter(|f| f["codec_type"] == genre).collect::<Vec<_>>();
    let ([image], [son]) = (&flux("video")[..], &flux("audio")[..]) else { unreachable!("{vu}") };
    let dits = |flux: &Value, noms: &[&str]| noms.iter().map(|nom| flux[*nom].as_str().unwrap_or("rien").to_owned()).collect::<Vec<_>>();
    assert_eq!(dits(image, &["codec_name", "pix_fmt", "color_range", "color_space", "color_transfer", "color_primaries"]), ["h264", "yuv420p", "tv", "bt709", "bt709", "bt709"]);
    assert_eq!((&image["width"], &image["height"]), (&json!(COTES.0), &json!(COTES.1)));
    assert_eq!(dits(image, &["nb_read_packets", "r_frame_rate"]), [images.to_string(), "30/1".into()]);
    assert_eq!((dits(son, &["codec_name", "sample_rate"]), &son["channels"]), (vec!["aac".to_owned(), "48000".into()], &json!(2)));
    let duree: f64 = vu["format"]["duration"].as_str().unwrap().parse().unwrap();
    assert!((duree - f64::from(images) / 30.0).abs() < 1.0 / 30.0, "{duree}");
    let octets = fs::read(chemin).unwrap();
    let ou = |nom: &[u8]| octets.windows(4).position(|o| o == nom).unwrap();
    assert!(ou(b"moov") < ou(b"mdat"));
}

pub(super) fn sur_mesure((lufs, crete): (f64, f64)) {
    assert!((lufs + 14.0).abs() <= 0.5 && crete < -1.0, "{lufs} LUFS, {crete} dB");
}

fn pose(atelier: &Atelier) -> EtatPose {
    atelier.scene.banc.pose()
}

#[test]
fn un_export_donne_un_fichier_controle_et_une_fiche_a_jour_sans_toucher_au_film() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    let film = || crate::reperes::empreinte(&fs::read(atelier.place("film.mp4")).unwrap());
    let (avant, annonces) = (film(), banc.ecouter());
    let travail = atelier.exporter("Le jardin / d'été").unwrap();
    // La page apprend d'une annonce que c'est à elle, et n'a rien à deviner.
    attendre("l'annonce", || annonces.try_iter().any(|a| a == Evenement::Export { travail: travail.clone() }).then_some(()));
    let vu = atelier.commencer(&travail, false).unwrap();
    assert_eq!((vu.images, vu.images_par_s, (vu.largeur, vu.hauteur), vu.montage.plans.len(), vu.medias.len()), (90, 30, COTES, 2, 1));
    let part = |annonce: Evenement| match annonce {
        Evenement::Travail { travail: Travail { genre: GenreTravail::Export, etat: EtatTravail::EnCours { part }, .. } } => Some(part),
        _ => None,
    };
    // La moitié des images : la moitié du temps donné au dessin.
    atelier.envoyer(&travail, 0, 45, &[]).unwrap();
    attendre("l'avancement", || annonces.try_iter().filter_map(part).find(|part| (part - 0.45).abs() < 1e-9));
    annonces.try_iter().for_each(drop);
    atelier.dessiner(&travail, 90);
    assert_eq!(banc.fin(&travail), FINI);
    assert!(annonces.try_iter().any(|a| a == Evenement::Videos { videos: Some(vec![atelier.scene.id.clone()]) }));
    assert_eq!(atelier.restes(), ["Le jardin _ d'été-finale.mp4"]);
    let finale = atelier.place("Le jardin _ d'été-finale.mp4");
    conforme(&finale, 90);
    sur_mesure(entendre(&finale));

    let fiche = banc.fiche(&atelier.scene.id);
    let piece = &fiche.pieces[&Role::Finale];
    assert_eq!((piece.chemin.as_str(), piece.choisi, &piece.repere), ("film/Le jardin _ d'été-finale.mp4", false, &crate::reperes::repere(&finale).unwrap()));
    let fabrique = &fiche.fabriques[&Role::Finale];
    assert_eq!((fabrique.depart.as_deref(), &fabrique.element), (Some("film/film.mp4"), &None));
    assert_eq!((fiche.musique.choix, fiche.musique.deja.iter().map(Id::as_str).collect::<Vec<_>>()), (ChoixMusique::DejaDedans, vec!["calme"]));
    assert_eq!((banc.historique()[0].as_str(), film()), ("Vidéo exportée", avant));
}

#[test]
fn le_secours_donne_le_meme_fichier() {
    let atelier = Atelier::a_exporter(programmes());
    let travail = atelier.exporter("jardin").unwrap();
    // La page essaie d'abord elle-même, envoie un début, puis renonce : tout repart de la première image.
    atelier.a_dessiner(&travail, false);
    atelier.envoyer(&travail, 0, 12, b"un debut").unwrap();
    // Rechargée pendant le secours, de même.
    let images = atelier.commencer(&travail, true).unwrap().images;
    let points = (COTES.0 * COTES.1) as usize;
    let dessiner = |image: u32, gris: u32| {
        let mut nv12 = vec![gris as u8; points];
        // Du rose : sur un gris, des couleurs mal comprises ne se verraient pas.
        nv12.extend([90, 200].repeat(points / 4));
        atelier.envoyer(&travail, 0, image, &nv12)
    };
    (0..5).for_each(|image| dessiner(image, 200).unwrap());
    atelier.commencer(&travail, true).unwrap();
    for image in 0..images {
        dessiner(image, 16 + image).unwrap();
        atelier.envoyer(&travail, 0, image, &[]).unwrap();
    }
    assert!(dessiner(images, 200).is_err());
    atelier.finir(&travail, images, None).unwrap();
    assert_eq!(atelier.scene.banc.fin(&travail), FINI);
    assert_eq!(atelier.restes(), ["jardin-finale.mp4"]);
    let finale = atelier.place("jardin-finale.mp4");
    conforme(&finale, 90);
    sur_mesure(entendre(&finale));
    // Chaque image est à sa place, et ses couleurs n'ont pas bougé.
    let lus = Command::new(FFMPEG).args(["-v", "error", "-i"]).arg(&finale).args(["-vf", "crop=2:2:640:360,format=yuv420p", "-f", "rawvideo", "-"]).output().unwrap().stdout;
    let vues: Vec<_> = lus.chunks(6).map(|i| [i[0], i[4], i[5]]).collect();
    let proches = |lue: &[u8; 3], voulue: [u8; 3]| lue.iter().zip(voulue).all(|(lu, voulu)| lu.abs_diff(voulu) <= 2);
    assert!(vues.iter().zip(16..).all(|(lue, gris)| proches(lue, [gris, 90, 200])) && vues.len() == 90, "{vues:?}");
}

#[test]
fn la_version_suit_le_montage_et_se_remplace_sous_le_meme_nom() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    assert_eq!((atelier.mener("jardin", 90), pose(&atelier)), (FINI, EtatPose::AJour));
    // Désignée par l'utilisateur, elle le reste quand la neuve prend sa place.
    let choisie = || banc.fiche(&atelier.scene.id).pieces[&Role::Finale].choisi;
    banc.ok(json!({ "type": "designer", "video": atelier.scene.id, "role": "finale", "chemin": "film/jardin-finale.mp4" }));
    let musique = avec(partie("m", "calme"), json!({ "debut_s": 1.5, "volume": -9.0, "baisse_db": 10.0 }));
    atelier.scene.changer("volume", json!([{ "quoi": "poser_son", "piste": "p", "son": musique }])).unwrap();
    assert_eq!(pose(&atelier), EtatPose::Depassee);
    crate::essais::historique::basculer(banc, "annuler");
    assert_eq!(pose(&atelier), EtatPose::AJour);

    // Changé pendant l'export : la version est celle du clic, donc déjà « à refaire ».
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, false);
    crate::essais::historique::basculer(banc, "retablir");
    atelier.dessiner(&travail, 90);
    assert_eq!((banc.fin(&travail), pose(&atelier)), (FINI, EtatPose::Depassee));
    // La version d'avant était de Régie, intacte et du même nom : la neuve a pris sa place.
    assert_eq!((atelier.restes(), choisie()), (vec!["jardin-finale.mp4".to_owned()], true));

    // Un autre nom laisse l'ancienne ; un fichier retouché ailleurs reste à l'utilisateur.
    assert_eq!(atelier.mener("verger", 90), FINI);
    assert_eq!((atelier.restes(), choisie()), (vec!["jardin-finale.mp4".to_owned(), "verger-finale.mp4".into()], false));
    fs::write(atelier.place("verger-finale.mp4"), "à moi").unwrap();
    assert_eq!(atelier.mener("verger", 90), FINI);
    assert_eq!(atelier.restes(), ["jardin-finale.mp4", "verger-finale-2.mp4", "verger-finale.mp4"]);
    // Celle qui porte un numéro se remplace aussi.
    assert_eq!(atelier.mener("verger", 90), FINI);
    assert_eq!((atelier.restes().len(), fs::read_to_string(atelier.place("verger-finale.mp4")).unwrap()), (3, "à moi".into()));
}

/// L'export d'une vidéo peut servir de plan dans le montage d'une autre : le remplacer changerait cette autre vidéo.
#[test]
fn une_version_que_lit_un_montage_n_est_pas_remplacee() {
    let atelier = Atelier::a_exporter(programmes());
    assert_eq!(atelier.mener("jardin", 90), FINI);
    let Some(OrigineMedia::Fichier { source, .. }) = atelier.scene.montage().medias.first().map(|m| m.origine.clone()) else { unreachable!() };
    let finale = atelier.place("jardin-finale.mp4");
    let origine = OrigineMedia::Fichier { source, chemin: "film/jardin-finale.mp4".into(), repere: crate::reperes::repere(&finale).unwrap() };
    let media = MediaMontage { id: Id::try_from("sortie".to_owned()).unwrap(), origine, nom: "jardin-finale.mp4".into(), genre: Genre::Video, mesures: mesures(3.0) };
    atelier.scene.poser_sans_page(|montage| montage.medias.push(media)).unwrap();
    let avant = fs::read(&finale).unwrap();
    assert_eq!(atelier.mener("jardin", 90), FINI);
    assert_eq!(atelier.restes(), ["jardin-finale-2.mp4", "jardin-finale.mp4"]);
    assert_eq!(fs::read(&finale).unwrap(), avant);
}
