//! Le son d'un montage exporté seul : le même mélange que la vidéo, sans image, sans la page, et sans toucher à la fiche.
use super::export_fini::{entendre, sonder, sur_mesure};
use super::export_page::FINI;
use super::export_son::{atelier, ranger, SILENCE};
use super::preparer::Atelier;
use super::sons_d_abord::sons_seuls;
use super::*;
#[cfg(unix)]
use crate::essais::fabrique::attendre;
use crate::essais::plateau::programmes;
use crate::essais::studio::{db, ecouter, note};
use regie_formats::{CodeErreur, EtatTravail, Evenement, Role};

const FORMATS: [(&str, &str); 2] = [("m4a", "aac"), ("wav", "pcm_s16le")];

/// Jusqu'au bout, sans que rien ne dessine. Rend l'adresse où le son se lit.
fn exporter(atelier: &Atelier, format: &str) -> String {
    let travail = atelier.demander_l_export("jardin", json!({ "format": format })).unwrap();
    match atelier.scene.banc.fin(&travail) {
        EtatTravail::Fini { adresse: Some(adresse) } => adresse,
        autre => unreachable!("{autre:?}"),
    }
}

/// Une seule piste, du son, de cette durée : aucune image, pas même une couverture.
fn que_du_son(chemin: &Path, codec: &str, duree_s: f64) {
    let vu = sonder(chemin);
    let [son] = &vu["streams"].as_array().unwrap()[..] else { unreachable!("{vu}") };
    assert_eq!([&son["codec_type"], &son["codec_name"], &son["sample_rate"], &son["channels"]], [&json!("audio"), &json!(codec), &json!("48000"), &json!(2)]);
    let duree: f64 = vu["format"]["duration"].as_str().unwrap().parse().unwrap();
    assert!((duree - duree_s).abs() < 0.05, "{duree} au lieu de {duree_s}");
}

#[test]
fn une_voix_et_une_musique_sortent_en_m4a_et_en_wav() {
    let atelier = sons_seuls();
    let duree_s = atelier.scene.montage().duree_s();
    for (format, codec) in FORMATS {
        exporter(&atelier, format);
        let fichier = atelier.place(&format!("jardin-son.{format}"));
        que_du_son(&fichier, codec, duree_s);
        sur_mesure(entendre(&fichier));
        // La voix et la musique, et rien là où personne ne joue.
        let son = ecouter(&fichier);
        let niveau = |frequence: f64| db(note(&son, frequence, 1.0, 5.0));
        assert!(niveau(440.0) > -40.0 && niveau(1000.0) > -40.0 && niveau(3000.0) < -60.0, "{} {} {}", niveau(440.0), niveau(1000.0), niveau(3000.0));
    }
    assert_eq!(atelier.restes(), ["jardin-son.m4a", "jardin-son.wav"]);
}

#[test]
fn un_montage_avec_des_plans_donne_le_son_de_sa_video_et_sa_fiche_ne_bouge_pas() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    assert_eq!(atelier.mener("jardin", 90), FINI);
    let (de_la_video, fiche, historique) = (entendre(&atelier.place("jardin-finale.mp4")), banc.fiche(&atelier.scene.id), banc.historique());
    for (format, codec) in FORMATS {
        exporter(&atelier, format);
        let fichier = atelier.place(&format!("jardin-son.{format}"));
        que_du_son(&fichier, codec, 3.0);
        let seul = entendre(&fichier);
        assert!((seul.0 - de_la_video.0).abs() < 0.5 && seul.1 < -1.0, "{seul:?} au lieu de {de_la_video:?}");
    }
    // Ni son étape, ni sa version finale, ni le choix de sa musique.
    assert_eq!((banc.fiche(&atelier.scene.id), banc.historique()), (fiche, historique));
}

#[test]
fn un_son_deja_la_ne_se_remplace_jamais() {
    let atelier = sons_seuls();
    exporter(&atelier, "wav");
    let premier = fs::read(atelier.place("jardin-son.wav")).unwrap();
    exporter(&atelier, "wav");
    exporter(&atelier, "m4a");
    assert_eq!(atelier.restes(), ["jardin-son-2.wav", "jardin-son.m4a", "jardin-son.wav"]);
    assert_eq!(fs::read(atelier.place("jardin-son.wav")).unwrap(), premier);
}

/// L'écran retrouve le fichier par l'adresse que rend le travail, et l'appli entière apprend qu'il est là.
#[test]
fn le_son_pose_s_annonce_et_s_ecoute_a_l_adresse_de_la_video() {
    let atelier = sons_seuls();
    let (id, annonces) = (atelier.scene.id.clone(), atelier.scene.banc.ecouter());
    let adresse = exporter(&atelier, "m4a");
    assert!(annonces.try_iter().any(|a| a == Evenement::Videos { videos: Some(vec![id.clone()]) }));
    let Reponse::Video(detail) = atelier.scene.banc.ok(json!({ "type": "video", "video": id })) else { unreachable!() };
    let trouve = detail.fichiers.iter().find(|f| f.adresse.as_ref() == Some(&adresse)).unwrap();
    assert_eq!((trouve.nom.as_str(), trouve.role), ("jardin-son.m4a", None));
}

#[test]
fn un_montage_sans_aucun_son_est_refuse_tout_de_suite() {
    let atelier = atelier(SILENCE);
    let muet = avec(plan("prise", 0.0, 8.0), json!({ "media": "prise", "muet": true }));
    ranger(&atelier.scene.banc, "fond", 8.0, "sine=f=1000:d=8:r=48000");
    // Une piste coupée ne s'entend pas : elle ne compte pas.
    atelier.scene.changer("couper", json!([
        { "quoi": "poser_plan", "plan": muet, "rang": null },
        { "quoi": "poser_piste", "id": "p", "sorte": "musique", "coupee": true }, poser_son("p", "f", "fond", 0.0),
    ])).unwrap();
    for (format, _) in FORMATS {
        let refus = atelier.demander_l_export("jardin", json!({ "format": format })).unwrap_err();
        assert_eq!((refus.code, refus.message.as_str()), (CodeErreur::DemandeInvalide, "Il n'y a aucun son à exporter dans ce montage. Ajoute une voix, une musique ou un bruitage, ou exporte la vidéo."));
    }
    // Refusé, il ne retient pas la place : la vidéo, elle, s'exporte.
    assert_eq!(atelier.mener("jardin", 240), FINI);
}

/// Une image perdue n'empêche pas d'en sortir le son : on ne la lit pas.
#[test]
fn une_image_introuvable_n_empeche_pas_d_exporter_le_son() {
    let atelier = sons_seuls();
    let photo = atelier.poser_dedans("recolte.png", "-f lavfi -i color=green:s=320x568 -frames:v 1");
    atelier.entrer(json!([photo]), false, Some(0.0), None);
    fs::remove_file(atelier.place("recolte.png")).unwrap();
    assert!(atelier.exporter("jardin").is_err());
    exporter(&atelier, "m4a");
    que_du_son(&atelier.place("jardin-son.m4a"), "aac", atelier.scene.montage().duree_s());
}

#[cfg(unix)]
#[test]
fn arrete_en_route_il_ne_laisse_rien() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = crate::essais::plateau::ffmpeg_retenu(outils.path());
    let atelier = Atelier::a_exporter(programmes);
    let (avant, banc) = (super::export_page::avant(&atelier), &atelier.scene.banc);
    exporter(&atelier, "m4a");
    fs::remove_file(atelier.place("jardin-son.m4a")).unwrap();
    fs::remove_file(&numero).unwrap();
    fs::write(&bloque, "").unwrap();
    // Les copies sont faites : c'est le mélange qui attend FFmpeg.
    let travail = atelier.demander_l_export("jardin", json!({ "format": "m4a" })).unwrap();
    attendre("FFmpeg", || numero.exists().then_some(()));
    assert!(!atelier.restes().is_empty());
    // Un seul export à la fois, de quelque sorte qu'il soit.
    for autre in [json!({}), json!({ "format": "wav" })] {
        assert_eq!(atelier.demander_l_export("autre", autre).unwrap_err().code, CodeErreur::Occupe);
    }
    banc.ok(json!({ "type": "arreter_travail", "travail": travail }));
    assert_eq!(banc.fin(&travail), EtatTravail::Arrete);
    super::export_page::rien_n_a_change(&atelier, &avant);
}

/// Sans vidéo à côté de lui, il passerait pour elle : c'est le fichier le plus récent de son dossier.
#[test]
fn le_son_exporte_ne_devient_pas_la_video_a_regarder() {
    let atelier = sons_seuls();
    let banc = &atelier.scene.banc;
    let regarder = || banc.fiche(&atelier.scene.id).pieces.get(&Role::Regarder).map(|p| p.chemin.clone());
    let depart = regarder();
    fs::remove_file(atelier.place("film.mp4")).unwrap();
    exporter(&atelier, "m4a");
    exporter(&atelier, "m4a");
    banc.relire();
    assert_eq!(regarder(), depart);
    // Rendre le choix à Régie ne le lui fait pas prendre non plus.
    banc.ok(json!({ "type": "designer", "video": atelier.scene.id, "role": "regarder", "chemin": null }));
    assert_eq!(regarder(), None);
    // Choisi par l'utilisateur, il le reste.
    banc.ok(json!({ "type": "designer", "video": atelier.scene.id, "role": "regarder", "chemin": "film/jardin-son.m4a" }));
    banc.relire();
    assert_eq!(regarder().as_deref(), Some("film/jardin-son.m4a"));
}

#[test]
fn pose_parmi_des_podcasts_il_n_en_est_pas_un_de_plus() {
    let banc = Banc::sans_source();
    banc.poser("sons/Semis d'été.mp3", "un podcast", 1);
    banc.ajouter("sons", "fichier");
    banc.poser("sons/Semis d'été-son.m4a", "son export", 2);
    banc.poser("sons/Semis d'été-son-2.wav", "le suivant", 3);
    // Celui-là, l'utilisateur l'a nommé ainsi lui-même.
    banc.poser("sons/Récolte-son.wav", "un autre podcast", 4);
    banc.relire();
    assert_eq!(banc.fiches().len(), 2, "{:?}", banc.fiches().keys());
}
