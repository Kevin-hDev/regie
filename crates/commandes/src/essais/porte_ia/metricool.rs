//! Metricool par la porte des IA : elle relit, relie et met de côté ; se connecter reste à l'utilisateur.
use super::a_faire::{ligne, liste};
use super::lots::agir;
use super::*;
use crate::essais::metricool::Scene;
use crate::horloge::{date, millis};

fn combien(liste: &Value, quoi: &str) -> Option<u64> {
    let ligne = ligne(liste, quoi)?;
    assert_eq!(ligne["guide"], "chiffres");
    ligne["combien"].as_u64()
}

#[test]
fn elle_relit_puis_relie_ce_que_regie_ne_reconnait_pas() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    let videos = scene.banc.poser_fiches(1);
    let le = date(millis() - 48 * 60 * 60 * 1000);
    let billet = |numero: u64, texte: &str, etat: &str| json!({ "id": numero, "publicationDate": { "dateTime": le.trim_end_matches('Z'), "timezone": "UTC" }, "text": texte, "providers": [{ "network": "tiktok", "status": etat, "publicUrl": if etat == "PUBLISHED" { format!("https://www.tiktok.com/@compte/video/{numero}") } else { String::new() } }], "draft": false });
    scene.rendre("publications", json!({ "data": [billet(1, "Mes vacances", "PUBLISHED"), billet(2, "Un vieux film", "PUBLISHED"), billet(4, "Un vieux film", "PUBLISHED"), billet(3, "Celle qui a raté", "ERROR")] }));
    // Le même texte deux fois sur le même réseau : Régie propose la vidéo aux deux. « Mes vacances » n'est à aucune.
    scene.banc.ok(json!({ "type": "ecrire_legende", "video": videos[0], "reseau": "tiktok", "texte": "Un vieux film" }));
    let porte = Porte::ouverte(scene.banc);

    assert_eq!(combien(&liste(&porte), "Metricool à relire"), Some(1));
    assert_eq!(porte.lire(json!({ "type": "lire_chiffres" }))["metricool"], json!({ "connecte": true, "lu_le": null }));
    assert_eq!(porte.lire(agir("Relire Metricool", vec![json!({ "type": "lire_metricool" })]))["faites"], 1);
    let lues = liste(&porte);
    assert_eq!(["à relire", "à relier", "pas pu publier"].map(|quoi| combien(&lues, quoi)), [None, Some(2), Some(1)]);

    let vu = porte.lire(agir("Voir les publications", vec![json!({ "type": "metricool" })]))["actions"][0]["donnees"].clone();
    let numero = |ou: &str, texte: &str| vu[ou].as_array().unwrap().iter().find(|p| p["texte"] == texte).unwrap()["publication"].as_str().unwrap().to_owned();
    let choix = json!({ "2": videos[0], "4": null, (numero("pas_parties", "Celle qui a raté")): null });
    assert_eq!(porte.lire(agir("Relier les publications", vec![json!({ "type": "relier_publications", "choix": choix })]))["faites"], 1);
    let faites = liste(&porte);
    assert_eq!(["à relire", "à relier", "pas pu publier"].map(|quoi| combien(&faites, quoi)), [None; 3]);
}

#[test]
fn se_connecter_et_se_deconnecter_restent_a_l_utilisateur() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    let ouvertes = scene.ouvertes.lock().unwrap().len();
    let porte = Porte::ouverte(scene.banc);
    let rendu = porte.lire(agir("Metricool", vec![json!({ "type": "connecter_metricool" }), json!({ "type": "oublier_metricool" })]));
    assert_eq!((&rendu["faites"], &rendu["refusees"]), (&json!(0), &json!(2)));
    assert_eq!(scene.ouvertes.lock().unwrap().len(), ouvertes, "aucune page ne s'ouvre dans son navigateur");
    assert_eq!(porte.lire(json!({ "type": "lire_chiffres" }))["metricool"]["connecte"], true);
}
