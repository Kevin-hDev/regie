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
