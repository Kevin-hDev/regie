//! Un gros compte passe ; des réponses sans mesure arrêtent la lecture.
use super::metricool::Scene;
use super::*;
use regie_formats::CodeErreur;

fn marques(scene: &Scene, combien: u64) {
    let une = |id| json!({ "id": id, "label": "Marque", "networksData": { "instagramData": null, "tiktokData": null, "youtubeData": null } });
    scene.rendre("marques", json!({ "data": (1..=combien).map(une).collect::<Vec<_>>() }));
}

#[test]
fn quarante_marques_se_lisent() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    marques(&scene, 40);
    scene.lire().unwrap();
}

#[test]
fn des_reponses_enormes_en_tout_arretent_la_lecture() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    marques(&scene, 40);
    scene.rendre("publications", json!({ "data": [], "autre": "a".repeat(7 << 20) }));
    assert_eq!(scene.lire().unwrap_err().code, CodeErreur::Occupe);
    assert!(scene.voir().lu_le.is_none());
    let demandes = scene.lu("entrees").matches("getScheduledPosts").count();
    assert!(demandes < 25, "{demandes}");
}
