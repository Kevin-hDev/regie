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

/// Deux publications au même texte que la vidéo rendue, une qui n'est à aucune vidéo, et une que Metricool n'a pas pu publier.
fn quatre_publications() -> (Porte, String) {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    let videos = scene.banc.poser_fiches(1);
    let le = date(millis() - 48 * 60 * 60 * 1000);
    let billet = |numero: u64, texte: &str, etat: &str| json!({ "id": numero, "publicationDate": { "dateTime": le.trim_end_matches('Z'), "timezone": "UTC" }, "text": texte, "providers": [{ "network": "tiktok", "status": etat, "publicUrl": if etat == "PUBLISHED" { format!("https://www.tiktok.com/@compte/video/{numero}") } else { String::new() } }], "draft": false });
    scene.rendre("publications", json!({ "data": [billet(1, "Mes vacances", "PUBLISHED"), billet(2, "Un vieux film", "PUBLISHED"), billet(4, "Un vieux film", "PUBLISHED"), billet(3, "Celle qui a raté", "ERROR")] }));
    // Le même texte deux fois sur le même réseau : Régie propose la vidéo aux deux. « Mes vacances » n'est à aucune.
    scene.banc.ok(json!({ "type": "ecrire_legende", "video": videos[0], "reseau": "tiktok", "texte": "Un vieux film" }));
    (Porte::ouverte(scene.banc), videos[0].to_string())
}

#[test]
fn elle_relit_puis_relie_ce_que_regie_ne_reconnait_pas() {
    let (porte, video) = quatre_publications();
    assert_eq!(combien(&liste(&porte), "Metricool à relire"), Some(1));
    assert_eq!(porte.lire(json!({ "type": "lire_chiffres" }))["metricool"], json!({ "connecte": true, "lu_le": null }));
    assert_eq!(porte.lire(agir("Relire Metricool", vec![json!({ "type": "lire_metricool" })]))["faites"], 1);
    let lues = liste(&porte);
    assert_eq!(["à relire", "à relier", "pas pu publier"].map(|quoi| combien(&lues, quoi)), [None, Some(2), Some(1)]);

    let vu = porte.lire(agir("Voir les publications", vec![json!({ "type": "metricool" })]))["actions"][0]["donnees"].clone();
    let numero = |ou: &str, texte: &str| vu[ou].as_array().unwrap().iter().find(|p| p["texte"] == texte).unwrap()["publication"].as_str().unwrap().to_owned();
    let choix = json!({ "2": video, "4": null, (numero("pas_parties", "Celle qui a raté")): null });
    assert_eq!(porte.lire(agir("Relier les publications", vec![json!({ "type": "relier_publications", "choix": choix })]))["faites"], 1);
    let faites = liste(&porte);
    assert_eq!(["à relire", "à relier", "pas pu publier"].map(|quoi| combien(&faites, quoi)), [None; 3]);
}

/// Toute la liste à chaque action, avec ses chiffres, remplissait la mémoire de l'IA de publications qui n'attendent rien.
#[test]
fn une_action_ne_rend_que_ce_qui_attend_une_reponse() {
    let (porte, video) = quatre_publications();
    let faire = |action: Value| porte.lire(agir("Metricool", vec![action]))["actions"][0]["donnees"].clone();
    let numeros = |rendu: &Value, ou: &str| rendu[ou].as_array().unwrap().iter().map(|p| p["publication"].as_str().unwrap().to_owned()).collect::<Vec<_>>();

    let lu = faire(json!({ "type": "lire_metricool" }));
    assert_eq!((numeros(&lu, "a_relier").len(), numeros(&lu, "pas_parties").len(), &lu["combien_sans_video"]), (2, 1, &json!(1)));
    assert!(lu["a_relier"].as_array().unwrap().iter().all(|p| p["video"] == video.as_str()));
    let ratee = numeros(&lu, "pas_parties")[0].clone();

    let relie = faire(json!({ "type": "relier_publications", "choix": { "2": video, "4": null, (ratee.clone()): null } }));
    assert!(relie["action"].is_string());
    assert_eq!(relie, json!({ "videos": 1, "action": relie["action"], "a_relier": [], "pas_parties": [], "combien_sans_video": 1 }));

    // La liste entière reste à une demande d'ici, sans les chiffres : ils ne disent pas de quelle vidéo il s'agit.
    let vu = faire(json!({ "type": "metricool" }));
    assert_eq!(vu["sans_video"], json!([{ "publication": "1", "le": vu["sans_video"][0]["le"], "texte": "Mes vacances", "reseaux": { "tiktok": { "etat": "en_ligne", "lien": "https://www.tiktok.com/@compte/video/1" } }, "video": null }]));
    assert_eq!((&vu["connecte"], numeros(&vu, "a_relier").len()), (&json!(true), 0));

    // Celle qu'elle avait mise de côté revient, sans proposition : la place est prise.
    let revu = faire(json!({ "type": "revoir_publications" }));
    assert_eq!((numeros(&revu, "pas_parties"), &revu["combien_sans_video"]), (vec![ratee], &json!(2)));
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
