//! Deux mille vidéos : les chiffres du rapport. À lancer en `--release`, seul : `cargo test --release -- --ignored charge --nocapture`.
use super::*;
use std::time::Instant;

fn chrono<T>(quoi: &str, action: impl FnOnce() -> T) -> T {
    let debut = Instant::now();
    let rendu = action();
    println!("{quoi:<45} {:>8.1} ms", debut.elapsed().as_secs_f64() * 1000.0);
    rendu
}

#[test]
#[ignore = "mesure, pas une vérification"]
fn deux_mille_videos_en_deux_mille_sous_dossiers() {
    let banc = Banc::sans_source();
    for i in 0..2000 {
        let dossier = format!("clips/vidéo {i:04}");
        // Assez gros pour que le repère lise deux bouts, comme sur un vrai fichier.
        banc.poser(&format!("{dossier}/film.mp4"), format!("{i}").repeat(60_000), i);
        banc.poser(&format!("{dossier}/script.txt"), format!("Le script numéro {i}"), i);
        banc.poser(&format!("{dossier}/legende.txt"), "#mots #clés", i);
    }
    chrono("examiner_source", || banc.examiner("clips", None));
    assert_eq!(chrono("ajouter_source (2 000 fiches)", || banc.ajouter("clips", "dossier")).ajoutees, 2000);
    chrono("videos, première", || banc.videos());
    let deuxieme = Instant::now();
    assert_eq!(chrono("videos, ensuite", || banc.videos()).len(), 2000);
    assert!(cfg!(debug_assertions) || deuxieme.elapsed().as_millis() < 100, "videos dépasse 100 ms");
    chrono("relire_sources, première", || banc.relire());
    let seconde = Instant::now();
    let bilan = chrono("relire_sources, seconde", || banc.relire());
    assert!((bilan.ajoutees, bilan.introuvables) == (0, 0));
    assert!(cfg!(debug_assertions) || seconde.elapsed().as_secs_f64() < 2.0, "la seconde relecture dépasse 2 s");
    let recherche = json!({ "type": "rechercher", "texte": "numéro 1999" });
    chrono("rechercher dans 2 000 scripts et légendes", || banc.ok(recherche));

    // La même chose pendant que FFprobe travaille : deux mille fichiers à mesurer.
    banc.regie.fermer();
    let banc = Banc { regie: ouvrir_avec(banc.dossier.path(), "ordi", super::plateau::programmes()), dossier: banc.dossier };
    chrono("demarrage", || banc.ok(json!({ "type": "demarrage" })));
    chrono("videos, première, avec FFmpeg", || banc.videos());
    std::thread::sleep(std::time::Duration::from_secs(1));
    let pendant = Instant::now();
    chrono("videos, pendant les mesures", || banc.videos());
    assert!(cfg!(debug_assertions) || pendant.elapsed().as_millis() < 100, "videos dépasse 100 ms pendant les mesures");
    assert!(banc.travaux().iter().any(|t| matches!(t.etat, regie_formats::EtatTravail::EnCours { .. })));
    chrono("fermer, pendant les mesures", || banc.regie.fermer());
}

#[test]
#[ignore = "mesure, pas une vérification"]
fn ouvrir_deux_mille_videos_et_mille_elements_puis_lister_cent_actions() {
    let mut banc = Banc::pret();
    let ids = banc.poser_fiches(2000);
    // Cinquante retours sur chacune, comme dans un atelier qui a vécu.
    let modele = |i: usize| -> regie_formats::Retour { serde_json::from_value(json!({ "id": format!("r{i}"), "instant_s": 1.5, "texte": "Le texte arrive trop tard sur la voix, avance-le un peu.", "point": null, "etat": "fait", "reponse": "Avancé.", "par": "ia", "cree_le": maintenant() })).unwrap() };
    for id in &ids {
        banc.ailleurs(id, |f| f.retours = (0..50).map(modele).collect());
    }
    fs::create_dir_all(banc.chemin("Regie/bibliotheque")).unwrap();
    for i in 0..1000 {
        let element = super::bibliotheque::element(&format!("son{i:04}"));
        fs::write(banc.chemin(&format!("Regie/bibliotheque/{}.json", element.id)), serde_json::to_vec_pretty(&element).unwrap()).unwrap();
    }
    chrono("fermer, rouvrir, 2 000 fiches et 1 000 éléments", || banc.relancer());
    for i in 0..100 {
        banc.ok(json!({ "type": "renommer", "video": ids[0], "titre": format!("Titre {i}") }));
    }
    let lister = |video: Value| json!({ "type": "historique", "video": video });
    let montrees = chrono("historique d'une vidéo, 100 actions", || super::historique::actions(&banc, Some(&ids[0])));
    assert_eq!((montrees.len(), montrees.iter().filter(|a| a.annulable).count()), (100, 1));
    chrono("historique de toutes, 100 actions", || banc.ok(lister(json!(null))));
    chrono("annuler", || banc.ok(json!({ "type": "annuler", "action": null })));
    chrono("rétablir", || banc.ok(json!({ "type": "retablir", "action": null })));
    chrono("revenir au début, 100 bascules", || banc.ok(json!({ "type": "revenir_a", "video": ids[0], "action": null })));
}
