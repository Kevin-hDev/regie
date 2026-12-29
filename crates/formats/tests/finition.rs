#![allow(clippy::unwrap_used)]
use regie_formats::*;
use serde_json::{from_value, json, Value};

fn partie(id: &str, avec: Value) -> Value {
    let mut une = json!({ "id": id, "morceau": "m", "debut_s": 0.0, "depart_s": 0.0, "duree_s": null, "vitesse": 1.0, "garder_hauteur": true, "volume": -19.0, "fondu_debut_s": 0.0, "fondu_fin_s": 1.5 });
    une.as_object_mut().unwrap().extend(avec.as_object().unwrap().clone());
    une
}

fn acceptees(pistes: Value) -> bool {
    from_value::<Action>(json!({ "type": "changer_musique", "video": "v", "pistes": pistes, "geste": "ajouter" })).unwrap().verifier().is_ok()
}

fn avec(champ: Value) -> bool {
    acceptees(json!([{ "id": "p", "coupee": false, "parties": [partie("a", champ)] }]))
}

#[test]
fn une_partie_reste_dans_ses_bornes() {
    assert!(avec(json!({})) && avec(json!({ "duree_s": bornes::PARTIE_MIN_S, "vitesse": 0.7, "volume": -40, "debut_s": bornes::INSTANT_MAX_S })));
    for mauvais in [
        json!({ "debut_s": -0.1 }), json!({ "depart_s": bornes::INSTANT_MAX_S + 1.0 }), json!({ "duree_s": 0.05 }), json!({ "vitesse": 0.69 }), json!({ "vitesse": 1.21 }),
        json!({ "volume": 10.1 }), json!({ "volume": -40.1 }), json!({ "fondu_debut_s": -1 }), json!({ "fondu_fin_s": 10.1 }),
    ] {
        assert!(!avec(mauvais.clone()), "accepté : {mauvais}");
    }
}

#[test]
fn un_volume_par_points_va_dans_l_ordre_du_temps() {
    let points = |liste: &[(f64, f64)]| avec(json!({ "volume": liste.iter().map(|(t, db)| json!({ "t": t, "db": db })).collect::<Vec<_>>() }));
    assert!(points(&[(0.0, -20.0), (4.0, -10.0)]));
    assert!(!points(&[]) && !points(&[(0.0, -20.0)]));
    assert!(!points(&[(4.0, -20.0), (4.0, -10.0)]) && !points(&[(4.0, -20.0), (1.0, -10.0)]) && !points(&[(0.0, -20.0), (4.0, 11.0)]));
    let droite: Vec<_> = (0..=bornes::POINTS_VOLUME_MAX).map(|n| (n as f64, -20.0)).collect();
    assert!(points(&droite[1..]) && !points(&droite));
}

#[test]
fn les_pistes_ne_sont_ni_vides_ni_trop_nombreuses_ni_en_double() {
    let piste = |id: String, parties: Vec<Value>| json!({ "id": id, "coupee": false, "parties": parties });
    let pistes = |combien: usize| (0..combien).map(|n| piste(format!("p{n}"), vec![partie(&format!("a{n}"), json!({}))])).collect::<Vec<_>>();
    assert!(acceptees(json!([])) && acceptees(json!(pistes(bornes::PISTES_MAX))) && !acceptees(json!(pistes(bornes::PISTES_MAX + 1))));
    assert!(!acceptees(json!([piste("p".into(), vec![])])));
    assert!(!acceptees(json!([piste("p".into(), vec![partie("a", json!({})), partie("a", json!({}))])])));
    let serrees = |combien: usize| json!([piste("p".into(), (0..combien).map(|n| partie(&format!("a{n}"), json!({}))).collect())]);
    assert!(acceptees(serrees(bornes::PARTIES_MAX)) && !acceptees(serrees(bornes::PARTIES_MAX + 1)));
}

#[test]
fn les_morceaux_deja_dedans_ne_se_notent_que_la() {
    let choisir = |choix: &str, deja: Value| from_value::<Action>(json!({ "type": "choisir_musique", "video": "v", "choix": choix, "deja": deja })).unwrap().verifier().is_ok();
    assert!(choisir("sans", json!([])) && choisir("dans_le_reseau", json!([])) && !choisir("dans_le_reseau", json!(["m"])) && choisir("deja_dedans", json!([])) && choisir("deja_dedans", json!(["m"])) && !choisir("sans", json!(["m"])));
    // Une vidéo sortie d'un montage peut faire entendre autant de sons qu'il en porte.
    let ids = |combien: usize| json!((0..combien).map(|n| format!("m{n}")).collect::<Vec<_>>());
    assert!(choisir("deja_dedans", ids(bornes::SONS_MONTAGE_MAX)) && !choisir("deja_dedans", ids(bornes::SONS_MONTAGE_MAX + 1)));
}

#[test]
fn seuls_comptent_les_elements_du_choix_retenu() {
    let id = |nom: &str| Id::try_from(nom.to_owned()).unwrap();
    let musique: Musique = from_value(json!({ "choix": "ici", "deja": ["z"], "pistes": [{ "id": "p", "coupee": true, "parties": [partie("a", json!({})), partie("b", json!({}))] }] })).unwrap();
    assert_eq!(musique.elements().into_iter().collect::<Vec<_>>(), [&id("m")]);
    assert_eq!(Musique { choix: ChoixMusique::DejaDedans, ..musique.clone() }.elements().into_iter().collect::<Vec<_>>(), [&id("z")]);
    assert!(Musique { choix: ChoixMusique::Sans, ..musique }.elements().is_empty());
}
