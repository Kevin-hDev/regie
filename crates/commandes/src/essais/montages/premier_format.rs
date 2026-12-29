//! Un montage écrit par une Régie du premier format, retrouvé sur le disque.
use super::*;
use crate::montages::trace;
use regie_formats::{Couleurs, Mouvement, SorteTransition, SousTitres, Transition, VERSION_MONTAGE};
use std::collections::BTreeSet;

/// Un vrai fichier de ce format, écrit par la Régie d'alors, et l'empreinte qu'elle en notait.
const ECRIT: &str = include_str!("premier-format.json");
const NOTEE: &str = "99dea4022b65ef77884a557fc31d94f1f40414d4ac8f902c952f7a539dc6c87f";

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

/// Changée par la mise à jour, aucun geste d'avant ne s'annulerait plus, et chaque vidéo exportée se dirait « à refaire ».
#[test]
fn son_empreinte_reste_celle_d_alors_tant_que_rien_de_neuf_ne_sert() {
    let ancien: Montage = serde_json::from_str(ECRIT).unwrap();
    assert_eq!((ancien.version, trace(&ancien).unwrap().as_str()), (1, NOTEE));
    let recrit = Montage { version: VERSION_MONTAGE, revision: 9, modifie_le: "2027-01-05T08:00:00Z".into(), ..ancien.clone() };
    assert_eq!(trace(&recrit).unwrap(), NOTEE);

    let texte = json!({ "id": "t", "debut_s": 0.0, "duree_s": 1.0, "x": 0.0, "y": 0.0, "rotation": 0.0, "opacite": 1.0, "arrivee": "aucune", "depart": "aucune", "contenu": { "sorte": "texte", "texte": "Semer", "style": SousTitres::default().style } });
    let neufs: [&dyn Fn(&mut Montage); 9] = [
        &|m| m.plans[1].vitesse = 1.5,
        &|m| m.plans[1].garder_hauteur = false,
        &|m| m.plans[1].mouvement = Some(Mouvement { de: 1.0, a: 1.2 }),
        &|m| m.plans[1].couleurs.lumiere = 0.1,
        &|m| m.plans[0].transition = Some(Transition { sorte: SorteTransition::Fondu, duree_s: 0.5 }),
        &|m| m.dessus.push(serde_json::from_value(texte.clone()).unwrap()),
        &|m| m.sous_titres.mot_par_mot = true,
        &|m| m.plans[1].muet = true,
        &|m| m.version = VERSION_MONTAGE + 1,
    ];
    let traces: BTreeSet<String> = neufs.iter().map(|changer| {
        let mut montage = recrit.clone();
        changer(&mut montage);
        trace(&montage).unwrap()
    }).chain([NOTEE.to_owned()]).collect();
    assert_eq!(traces.len(), neufs.len() + 1);
}
