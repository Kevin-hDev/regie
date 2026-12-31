#![allow(clippy::unwrap_used)]
use regie_formats::bornes::*;
use regie_formats::*;
use serde_json::{from_value, json, Value};

fn media(id: &str, genre: &str) -> Value {
    json!({ "id": id, "origine": { "type": "fichier", "source": "jardin", "chemin": "semis.mp4", "repere": { "octets": 1, "bouts": "a" } }, "nom": "semis.mp4", "genre": genre,
        "mesures": { "duree_s": 60.0, "largeur": 1080, "hauteur": 1920, "images_par_s": 30.0, "codec_video": "h264", "codec_son": "aac" } })
}

fn plan(id: &str) -> Value {
    json!({ "id": id, "media": "film", "debut_s": 0.0, "duree_s": 1.0, "volume": 0.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0, "muet": false, "compte_comme_voix": true,
        "cadrage": { "mode": "remplir", "zoom": 1.0, "rotation": 0.0, "x": 0.0, "y": 0.0, "opacite": 1.0, "miroir": false, "coupe": { "gauche": 0.0, "haut": 0.0, "droite": 0.0, "bas": 0.0 } } })
}

fn son(id: &str) -> Value {
    json!({ "id": id, "morceau": "air", "debut_s": 0.0, "depart_s": 0.0, "duree_s": 2.0, "vitesse": 1.0, "garder_hauteur": true, "volume": -19.0, "fondu_debut_s": 0.0, "fondu_fin_s": 1.5 })
}

fn piste(id: &str, sorte: &str, sons: Vec<Value>) -> Value {
    json!({ "id": id, "sorte": sorte, "coupee": false, "parties": sons })
}

fn montage() -> Value {
    json!({ "version": 1, "video": "tomates", "revision": 1, "format": { "proportions": "9:16", "images_par_s": 30, "fond": "noir" }, "medias": [media("film", "video"), media("air", "son")],
        "plans": [plan("a")], "pistes": [piste("p", "musique", vec![son("m")])], "modifie_le": "2026-01-01T00:00:00Z" })
}

/// Celui de départ, avec cette valeur à cette place.
fn avec(place: &str, valeur: impl Into<Value>) -> Value {
    let mut un = montage();
    *un.pointer_mut(place).unwrap() = valeur.into();
    un
}

fn tient(montage: Value) -> bool {
    from_value::<Montage>(montage).is_ok_and(|m| m.verifier().is_ok())
}

fn liste(nombre: usize, une: impl Fn(&str) -> Value) -> Vec<Value> {
    (0..nombre).map(|i| une(&format!("n{i}"))).collect()
}

/// Ce qu'un geste apporte, avant même de regarder le montage.
fn demande(changements: Vec<Value>) -> bool {
    from_value::<Action>(json!({ "type": "changer_montage", "video": "v", "revision": 1, "geste": "ajouter", "aimant": true, "changements": changements })).is_ok_and(|a| a.verifier().is_ok())
}

/// La valeur juste passe et la suivante est refusée, dans le montage relu comme dans le geste qui l'apporte.
#[test]
fn chaque_reglage_d_un_plan_s_arrete_a_sa_borne() {
    assert!(tient(montage()));
    for (place, juste, trop) in [
        ("/debut_s", MEDIA_MAX_S, MEDIA_MAX_S + 0.1), ("/debut_s", 0.0, -0.1), ("/duree_s", PARTIE_MIN_S, 0.099), ("/duree_s", MONTAGE_MAX_S, MONTAGE_MAX_S + 0.1),
        ("/fondu_debut_s", FONDU_MAX_S, 10.1), ("/fondu_fin_s", FONDU_MAX_S, 10.1), ("/volume", VOLUME_MAX_DB, 10.1), ("/volume", VOLUME_MIN_DB, -40.1),
        ("/cadrage/zoom", ZOOM_PLAN_MIN, 0.09), ("/cadrage/zoom", ZOOM_PLAN_MAX, 10.1), ("/cadrage/rotation", ROTATION_PLAN_MAX, 361.0), ("/cadrage/rotation", -ROTATION_PLAN_MAX, -361.0),
        ("/cadrage/x", DECALAGE_PLAN_MAX, 2.1), ("/cadrage/y", -DECALAGE_PLAN_MAX, -2.1), ("/cadrage/opacite", 1.0, 1.1), ("/cadrage/opacite", 0.0, -0.1),
        ("/cadrage/coupe/gauche", COUPE_MAX, 0.91), ("/cadrage/coupe/haut", COUPE_MAX, 0.91), ("/cadrage/coupe/droite", COUPE_MAX, 0.91), ("/cadrage/coupe/bas", 0.0, -0.1),
    ] {
        for (valeur, passe) in [(juste, true), (trop, false)] {
            let mut un = plan("a");
            *un.pointer_mut(place).unwrap() = json!(valeur);
            assert_eq!((tient(avec("/plans/0", un.clone())), demande(vec![json!({ "quoi": "poser_plan", "plan": un, "rang": null })])), (passe, passe), "{place} à {valeur}");
        }
    }
    let coupe = |bords: [f64; 4]| tient(avec("/plans/0/cadrage/coupe", json!({ "gauche": bords[0], "droite": bords[1], "haut": bords[2], "bas": bords[3] })));
    assert!(coupe([0.9, 0.05, 0.05, 0.9]) && !coupe([0.9, 0.06, 0.0, 0.0]) && !coupe([0.0, 0.0, 0.5, 0.46]));
}

#[test]
fn chaque_reglage_d_un_son_aussi() {
    for (champ, juste, trop) in [("baisse_db", BAISSE_MIN_DB, 2.9), ("baisse_db", BAISSE_MAX_DB, 24.1), ("vitesse", VITESSE_MIN, 0.69), ("vitesse", VITESSE_MAX, 1.21), ("duree_s", PARTIE_MIN_S, 0.05), ("debut_s", INSTANT_MAX_S, INSTANT_MAX_S + 1.0)] {
        for (valeur, passe) in [(juste, true), (trop, false)] {
            let mut un = son("m");
            un[champ] = json!(valeur);
            assert_eq!((tient(avec("/pistes/0/parties/0", un.clone())), demande(vec![json!({ "quoi": "poser_son", "piste": "p", "son": un })])), (passe, passe), "{champ} à {valeur}");
        }
    }
}

#[test]
fn un_montage_a_ses_places_comptees() {
    for (nombre, passe) in [(PLANS_MAX, true), (PLANS_MAX + 1, false)] {
        assert_eq!(tient(avec("/plans", liste(nombre, plan))), passe);
    }
    for (nombre, passe) in [(SONS_MONTAGE_MAX, true), (SONS_MONTAGE_MAX + 1, false)] {
        assert_eq!(tient(avec("/pistes/0/parties", liste(nombre, son))), passe);
    }
    for (nombre, passe) in [(PISTES_MAX, true), (PISTES_MAX + 1, false)] {
        assert_eq!(tient(avec("/pistes", liste(nombre, |id| piste(id, "voix", vec![son(&format!("s{id}"))])))), passe);
    }
    for (nombre, passe) in [(MEDIAS_MAX, true), (MEDIAS_MAX + 1, false)] {
        let medias = [media("film", "video"), media("air", "son")].into_iter().chain(liste(nombre - 2, |id| media(id, "image"))).collect::<Vec<_>>();
        assert_eq!(tient(avec("/medias", medias)), passe);
    }
    for (nombre, passe) in [(CHANGEMENTS_MAX, true), (CHANGEMENTS_MAX + 1, false)] {
        assert_eq!(demande(liste(nombre, |id| json!({ "quoi": "retirer_plan", "id": id }))), passe);
    }
    let deux = |seconde: f64| {
        let mut un = avec("/plans", json!([plan("a"), plan("b")]));
        un["plans"][1]["duree_s"] = json!(seconde);
        un
    };
    assert!(tient(deux(MONTAGE_MAX_S - 1.0)) && !tient(deux(MONTAGE_MAX_S - 0.9)));
    // Sans plan, c'est le dernier son qui compte.
    let sans_plan = |debut: f64| {
        let mut un = avec("/plans", json!([]));
        un["pistes"][0]["parties"][0]["debut_s"] = json!(debut);
        un
    };
    assert!(tient(sans_plan(MONTAGE_MAX_S - 2.0)) && !tient(sans_plan(MONTAGE_MAX_S - 1.9)));
}

#[test]
fn rien_n_y_designe_ce_qui_n_y_est_pas() {
    let deux_fois = |place: &str, une: Value| avec(place, json!([une, une]));
    for (faux, pourquoi) in [
        (avec("/plans/0/media", "absent"), "un plan sans fichier"), (avec("/pistes/0/parties/0/morceau", "absent"), "un son sans fichier"),
        (avec("/plans/0/media", "air"), "un son parmi les plans"), (avec("/medias/1/genre", "image"), "une image sur une piste"),
        (avec("/medias/0/genre", "texte"), "un texte"), (avec("/medias/0/genre", "autre"), "un fichier inconnu"),
        (deux_fois("/plans", plan("a")), "deux plans du même nom"), (deux_fois("/pistes/0/parties", son("m")), "deux sons du même nom"), (deux_fois("/medias", media("film", "video")), "deux fichiers du même nom"),
        (avec("/pistes/0/id", "a"), "une piste du nom d'un plan"), (avec("/pistes/0/parties/0/id", "p"), "un son du nom de sa piste"),
        (avec("/pistes/0/sorte", "image"), "une piste d'images"), (avec("/format/images_par_s", 29), "une cadence inconnue"),
        (avec("/medias/0/mesures/duree_s", MEDIA_MAX_S + 1.0), "un fichier trop long"), (avec("/medias/0/origine/chemin", "a".repeat(5_000)), "un chemin sans fin"),
    ] {
        assert!(!tient(faux), "accepté : {pourquoi}");
    }
    assert!(tient(avec("/medias/0/mesures/duree_s", MEDIA_MAX_S)));
    assert!(CADENCES.into_iter().all(|cadence| tient(avec("/format/images_par_s", cadence))));
}

/// La vitesse et « Baisser sous la voix » n'existent que pour une musique, et la seconde que dans un montage.
#[test]
fn une_voix_ne_s_etire_pas_et_ne_baisse_pas() {
    for (champ, valeur) in [("vitesse", 1.1), ("baisse_db", BAISSE_DEPART_DB)] {
        let mut un = montage();
        un["pistes"][0]["parties"][0][champ] = json!(valeur);
        assert!(tient(un.clone()));
        for sorte in ["voix", "bruitage"] {
            un["pistes"][0]["sorte"] = json!(sorte);
            assert!(!tient(un.clone()), "{champ} sur une piste {sorte}");
        }
    }
    let poser = |baisse: Value| {
        let mut une = son("m");
        une["baisse_db"] = baisse;
        from_value::<Action>(json!({ "type": "changer_musique", "video": "v", "geste": "ajouter", "pistes": [{ "id": "p", "coupee": false, "parties": [une] }] })).unwrap().verifier().is_ok()
    };
    assert!(poser(Value::Null) && !poser(json!(10.0)));
}

/// Une Régie plus récente a pu y mettre ce que celle-ci ne connaît pas ; une demande, elle, ne dit que des mots connus.
#[test]
fn un_champ_inconnu_se_lit_dans_un_montage_et_se_refuse_dans_un_geste() {
    let mut futur = montage();
    futur["textes"] = json!(["Semer"]);
    futur["plans"][0]["filtre"] = json!("chaud");
    assert!(tient(futur));
    assert!(demande(vec![json!({ "quoi": "plans_muets", "muets": true })]) && !demande(vec![json!({ "quoi": "plans_muets", "muets": true, "fort": 1 })]));
}

#[test]
fn les_images_se_comptent_comme_dans_la_page() {
    let format = FormatMontage { proportions: Proportions::Vertical, images_par_s: 30, fond: Fond::Noir };
    assert_eq!([0.34, 0.5 / 30.0, 0.49 / 30.0, 7.0].map(|t| format.image_de(t)), [10, 1, 0, 210]);
    assert_eq!(format.instant_de(10), 10.0 / 30.0);
}

#[test]
fn ecrire_les_sous_titres_dit_toujours_ce_que_deviennent_les_corrections() {
    let demande = |suite: Value| from_value::<Action>([json!({ "type": "ecrire_sous_titres", "video": "tomates" }), suite].iter().fold(json!({}), |mut tout, une| {
        tout.as_object_mut().unwrap().extend(une.as_object().unwrap().clone());
        tout
    }));
    assert!([true, false].iter().all(|garder| demande(json!({ "garder_corrigees": garder })).is_ok_and(|a| a.verifier().is_ok())));
    assert!(demande(json!({})).is_err() && demande(json!({ "garder_corrigees": true, "langue": "fr" })).is_err());
}

#[test]
fn un_export_se_verifie_a_l_entree() {
    let tient = |demande: Value| from_value::<Action>(demande).is_ok_and(|a| a.verifier().is_ok());
    let exporter = |champ: &str, valeur: Value| {
        let mut une = json!({ "type": "exporter_montage", "video": "tomates", "nom": "jardin", "taille": "1080p", "images_par_s": 30, "qualite": "conseillee" });
        une[champ] = valeur;
        tient(une)
    };
    assert!(CADENCES.iter().all(|c| exporter("images_par_s", json!(c))));
    assert!([0, 1, 29, 120, -30].iter().all(|c| !exporter("images_par_s", json!(c))));
    assert!(["720p", "1080p", "4k"].iter().all(|t| exporter("taille", json!(t))) && !exporter("taille", json!("8k")));
    assert!(["legere", "conseillee", "elevee"].iter().all(|q| exporter("qualite", json!(q))) && !exporter("qualite", json!("max")));
    assert!(!exporter("nom", json!(" ")) && !exporter("nom", json!("a".repeat(NOM_CARACTERES + 1))) && !exporter("chemin", json!("/ailleurs")));
    // Une demande d'avant ce champ ne le dit pas : pas de fichier à part.
    assert!([true, false].iter().all(|srt| exporter("srt", json!(srt))) && !exporter("srt", json!("oui")) && !exporter("srt", Value::Null));
    let sans = from_value::<Action>(json!({ "type": "exporter_montage", "video": "tomates", "nom": "jardin", "taille": "1080p", "images_par_s": 30, "qualite": "conseillee" }));
    assert!(matches!(sans, Ok(Action::ExporterMontage { srt: false, format: FormatExport::Video, .. })));
    // Le son seul : les deux formats que l'appli sait écrire.
    assert!(["video", "m4a", "wav"].iter().all(|f| exporter("format", json!(f))) && !exporter("format", json!("mp3")) && !exporter("format", Value::Null));

    let finir = |panne: Value| tient(json!({ "type": "finir_export", "travail": "t", "images": 90, "panne": panne }));
    assert!(finir(Value::Null) && finir(json!("é".repeat(PANNE_CARACTERES))) && !finir(json!("é".repeat(PANNE_CARACTERES + 1))));
}
