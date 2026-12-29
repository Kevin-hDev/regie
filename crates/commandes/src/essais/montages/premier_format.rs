//! Un montage écrit par une Régie du premier format, retrouvé sur le disque.
use super::*;
use regie_formats::{Couleurs, SousTitres};

/// Le fichier du montage, tel que l'écrivait le premier format.
fn vieillir(scene: &Scene) {
    let mut ancien: Value = serde_json::from_slice(&scene.octets()).unwrap();
    let retirer = |objet: &mut Value, champs: &[&str]| champs.iter().for_each(|champ| assert!(objet.as_object_mut().unwrap().remove(*champ).is_some(), "{champ}"));
    retirer(&mut ancien, &["dessus", "sous_titres"]);
    ancien["plans"].as_array_mut().unwrap().iter_mut().for_each(|plan| retirer(plan, &["vitesse", "garder_hauteur", "mouvement", "couleurs", "transition"]));
    ancien["version"] = json!(1);
    fs::write(scene.fichier(), ancien.to_string()).unwrap();
}

fn version(scene: &Scene) -> Value {
    serde_json::from_slice::<Value>(&scene.octets()).unwrap()["version"].clone()
}

#[test]
fn il_s_ouvre_sans_se_recrire_et_passe_au_format_d_aujourd_hui_au_premier_geste() {
    let mut scene = Scene::montee();
    vieillir(&scene);
    scene.banc.relancer();
    let lu = scene.montage();
    let plan = &lu.plans[0];
    assert_eq!((plan.vitesse, plan.garder_hauteur, plan.mouvement, plan.couleurs, plan.transition), (1.0, true, None, Couleurs::default(), None));
    assert_eq!((lu.dessus.len(), lu.sous_titres, version(&scene)), (0, SousTitres::default(), json!(1)));
    scene.changer("retirer", json!([{ "quoi": "retirer_plan", "id": "a" }])).unwrap();
    assert_eq!((version(&scene), scene.montage().plans.len()), (json!(2), 1));
}

#[test]
fn repris_d_une_sauvegarde_il_est_au_format_d_aujourd_hui() {
    let mut scene = Scene::montee();
    vieillir(&scene);
    scene.banc.relancer();
    scene.banc.sauvegarder();
    fs::write(scene.fichier(), "{").unwrap();
    scene.banc.ok(json!({ "type": "reprendre_montage", "video": scene.id }));
    assert_eq!((version(&scene), scene.montage().plans.len()), (json!(2), 2));
}
