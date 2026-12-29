//! Ce que le deuxième format ajoute à un montage : effets d'un plan, textes, images et sous-titres.
#![allow(clippy::unwrap_used)]
use regie_formats::bornes::*;
use regie_formats::*;
use serde_json::{from_value, json, to_value, Value};

/// Tel que Régie l'écrivait au premier format : aucun des champs venus depuis.
fn premier_format() -> Value {
    let media = |id: &str, genre: &str| {
        json!({ "id": id, "origine": { "type": "fichier", "source": "jardin", "chemin": "semis.mp4", "repere": { "octets": 1, "bouts": "a" } }, "nom": "semis.mp4", "genre": genre,
        "mesures": { "duree_s": 60.0, "largeur": 1080, "hauteur": 1920, "images_par_s": 30.0, "codec_video": "h264", "codec_son": "aac" } })
    };
    json!({ "version": 1, "video": "tomates", "revision": 1, "format": { "proportions": "9:16", "images_par_s": 30, "fond": "noir" }, "plans_muets": false,
        "medias": [media("film", "video"), media("air", "son"), media("photo", "image")],
        "plans": [{ "id": "a", "media": "film", "debut_s": 2.0, "duree_s": 4.0, "volume": 0.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0, "muet": false, "compte_comme_voix": true,
            "cadrage": { "mode": "remplir", "zoom": 1.0, "rotation": 0.0, "x": 0.0, "y": 0.0, "opacite": 1.0, "miroir": false, "coupe": { "gauche": 0.0, "haut": 0.0, "droite": 0.0, "bas": 0.0 } } }],
        "pistes": [], "modifie_le": "2026-01-01T00:00:00Z" })
}

fn style() -> Value {
    json!({ "police": "inter", "gras": true, "taille": 64.0, "couleur": "#FFcc00", "contour": { "couleur": "#000000", "epaisseur": 0.1 }, "fond": { "couleur": "#000000", "opacite": 0.5 }, "alignement": "centre", "largeur": 0.8 })
}

fn pose(id: &str, contenu: Value) -> Value {
    json!({ "id": id, "debut_s": 0.0, "duree_s": 2.0, "x": 0.0, "y": 0.0, "rotation": 0.0, "opacite": 1.0, "arrivee": "fondu", "depart": "aucune", "contenu": contenu })
}

fn texte(id: &str) -> Value {
    pose(id, json!({ "sorte": "texte", "texte": "Semer\nen mars", "style": style() }))
}

fn image(id: &str) -> Value {
    pose(id, json!({ "sorte": "media", "media": "photo", "depart_s": 0.0, "largeur": 0.5 }))
}

fn phrase(id: &str, debut: f64) -> Value {
    let fin = debut + 1.0;
    json!({ "id": id, "debut_s": debut, "fin_s": fin, "mots": [{ "debut_s": debut, "fin_s": fin, "texte": "semis" }], "corrigee": false })
}

/// Un montage complet, qui porte tout ce que le deuxième format sait dire.
fn plein() -> Value {
    let mut un = to_value(from_value::<Montage>(premier_format()).unwrap()).unwrap();
    un["plans"][0]["mouvement"] = json!({ "de": 1.0, "a": 1.2 });
    un["plans"][0]["transition"] = json!({ "sorte": "volet", "duree_s": 0.5 });
    un["dessus"] = json!([texte("t"), image("i")]);
    un["sous_titres"]["medias"] = json!([{ "media": "film", "phrases": [phrase("p1", 0.0), phrase("p2", 1.0)] }]);
    un
}

fn avec(mut un: Value, place: &str, valeur: impl Into<Value>) -> Value {
    *un.pointer_mut(place).unwrap() = valeur.into();
    un
}

fn tient(montage: Value) -> bool {
    from_value::<Montage>(montage).is_ok_and(|m| m.verifier().is_ok())
}

fn passe(changement: Value) -> bool {
    from_value::<Action>(json!({ "type": "changer_montage", "video": "v", "revision": 1, "geste": "texte", "aimant": true, "changements": [changement] })).is_ok_and(|a| a.verifier().is_ok())
}

#[test]
fn un_montage_du_premier_format_se_lit_avec_des_valeurs_neutres() {
    let lu: Montage = from_value(premier_format()).unwrap();
    assert!(lu.verifier().is_ok() && lu.dessus.is_empty() && lu.sous_titres == SousTitres::default());
    let plan = &lu.plans[0];
    assert_eq!((plan.vitesse, plan.garder_hauteur, plan.mouvement, plan.couleurs, plan.transition), (1.0, true, None, Couleurs::default(), None));
    assert_eq!((plan.fin_s(), Plan { vitesse: 1.5, ..plan.clone() }.fin_s()), (6.0, 8.0));
}

#[test]
fn chaque_effet_d_un_plan_s_arrete_a_sa_borne() {
    assert!(tient(plein()));
    for (place, juste, trop) in [
        ("/vitesse", VITESSE_PLAN_MIN, 0.49), ("/vitesse", VITESSE_PLAN_MAX, 2.01), ("/mouvement/de", 1.0, 0.99), ("/mouvement/a", MOUVEMENT_MAX, 2.01),
        ("/transition/duree_s", TRANSITION_MIN_S, 0.09), ("/transition/duree_s", TRANSITION_MAX_S, 2.01),
        ("/couleurs/lumiere", -1.0, -1.01), ("/couleurs/contraste", 1.0, 1.01), ("/couleurs/saturation", 1.0, 1.01),
    ] {
        for (valeur, tenu) in [(juste, true), (trop, false)] {
            let plan = avec(plein()["plans"][0].clone(), place, valeur);
            assert_eq!((tient(avec(plein(), "/plans/0", plan.clone())), passe(json!({ "quoi": "poser_plan", "plan": plan, "rang": null }))), (tenu, tenu), "{place} à {valeur}");
        }
    }
}

#[test]
fn chaque_reglage_d_un_texte_ou_d_une_image_aussi() {
    let trop_long = "a".repeat(TEXTE_MONTAGE_CARACTERES + 1);
    for (rang, place, juste, trop) in [
        (0, "/debut_s", json!(0.0), json!(-0.1)), (0, "/duree_s", json!(PARTIE_MIN_S), json!(0.09)), (0, "/duree_s", json!(MONTAGE_MAX_S), json!(MONTAGE_MAX_S + 0.1)),
        (0, "/x", json!(DECALAGE_PLAN_MAX), json!(2.1)), (0, "/y", json!(-DECALAGE_PLAN_MAX), json!(-2.1)), (0, "/rotation", json!(-ROTATION_PLAN_MAX), json!(-361.0)), (0, "/opacite", json!(0.0), json!(1.1)),
        (0, "/contenu/texte", json!(trop_long[1..]), json!(trop_long)), (0, "/contenu/texte", json!("un\ndeux"), json!("un\tdeux")), (0, "/contenu/texte", json!("a"), json!(" \n ")),
        (0, "/contenu/style/taille", json!(TAILLE_TEXTE_MIN), json!(9.9)), (0, "/contenu/style/taille", json!(TAILLE_TEXTE_MAX), json!(400.1)),
        (0, "/contenu/style/couleur", json!("#00aaFF"), json!("#00aaF")), (0, "/contenu/style/couleur", json!("#000000"), json!("rouge00")), (0, "/contenu/style/couleur", json!("#123456"), json!("#12345g")),
        (0, "/contenu/style/contour/epaisseur", json!(CONTOUR_TEXTE_MAX), json!(0.31)), (0, "/contenu/style/contour/couleur", json!("#ffffff"), json!("blanc")),
        (0, "/contenu/style/fond/opacite", json!(1.0), json!(1.1)), (0, "/contenu/style/fond/couleur", json!("#ffffff"), json!("")),
        (0, "/contenu/style/largeur", json!(LARGEUR_DESSUS_MAX), json!(4.1)), (0, "/contenu/style/police", json!("perso-jardin"), json!("../jardin")),
        (1, "/contenu/largeur", json!(LARGEUR_DESSUS_MIN), json!(0.01)), (1, "/contenu/largeur", json!(LARGEUR_DESSUS_MAX), json!(4.1)), (1, "/contenu/depart_s", json!(MEDIA_MAX_S), json!(-0.1)),
    ] {
        for (valeur, tenu) in [(juste, true), (trop, false)] {
            let dessus = avec(plein()["dessus"][rang].clone(), place, valeur.clone());
            assert_eq!((tient(avec(plein(), &format!("/dessus/{rang}"), dessus.clone())), passe(json!({ "quoi": "poser_dessus", "dessus": dessus, "rang": null }))), (tenu, tenu), "{place} à {valeur}");
        }
    }
}

/// L'empreinte d'un montage se prend sur ce texte : un champ qui ne sert pas ne doit pas y paraître.
#[test]
fn un_style_sans_effet_s_ecrit_comme_avant_eux() {
    let avant = r##"{"police":"inter","gras":true,"taille":64.0,"couleur":"#FFcc00","contour":{"couleur":"#000000","epaisseur":0.1},"fond":{"couleur":"#000000","opacite":0.5},"alignement":"centre","largeur":0.8}"##;
    assert_eq!(serde_json::to_string(&serde_json::from_str::<StyleTexte>(avant).unwrap()).unwrap(), avant);
    assert_eq!(serde_json::to_string(&serde_json::from_str::<StyleSousTitres>(avant).unwrap()).unwrap(), avant);
}

/// Un style où tout sert, et qui se relit comme il s'est écrit.
fn style_plein() -> Value {
    let mut un = style();
    for (nom, valeur) in [
        ("fond", json!({ "couleur": "#000000", "opacite": 0.5, "arrondi": 0.5, "marge": 0.2, "par_ligne": true })), ("majuscules", json!(true)), ("interlettrage", json!(0.05)), ("degrade", json!("#ff0066")),
        ("ombre", json!({ "couleur": "#000000", "opacite": 0.5, "flou": 0.1, "x": 0.0, "y": 0.05 })), ("lueur", json!({ "couleur": "#ff00cc", "force": 0.8 })),
    ] {
        un[nom] = valeur;
    }
    un
}

fn style_des_mots() -> Value {
    let mut un = style_plein();
    un["accent"] = json!({ "couleur": "#ffcc00", "cadre": "#ff0066", "agrandi": true, "reste": true });
    un["mots_affiches"] = json!(3);
    un["fondu_mots"] = json!(true);
    un
}

#[test]
fn chaque_effet_d_un_texte_s_ecrit_se_relit_et_s_arrete_a_sa_borne() {
    assert_eq!(to_value(from_value::<StyleTexte>(style_plein()).unwrap()).unwrap(), style_plein());
    assert_eq!(to_value(from_value::<StyleSousTitres>(style_des_mots()).unwrap()).unwrap(), style_des_mots());
    for (place, juste, trop) in [
        ("/interlettrage", json!(INTERLETTRAGE_MIN), json!(-0.11)), ("/interlettrage", json!(INTERLETTRAGE_MAX), json!(0.51)), ("/degrade", json!("#ABCDEF"), json!("bleu")),
        ("/fond/arrondi", json!(ARRONDI_FOND_MAX), json!(1.1)), ("/fond/arrondi", json!(0.0), json!(-0.1)), ("/fond/marge", json!(MARGE_FOND_MAX), json!(1.1)), ("/fond/marge", json!(0.0), json!(-0.1)),
        ("/ombre/couleur", json!("#ffffff"), json!("noir")), ("/ombre/opacite", json!(1.0), json!(1.1)), ("/ombre/flou", json!(OMBRE_TEXTE_MAX), json!(0.51)), ("/ombre/flou", json!(0.0), json!(-0.1)),
        ("/ombre/x", json!(-OMBRE_TEXTE_MAX), json!(-0.51)), ("/ombre/y", json!(OMBRE_TEXTE_MAX), json!(0.51)), ("/lueur/couleur", json!("#ffffff"), json!("")), ("/lueur/force", json!(1.0), json!(1.1)),
    ] {
        for (valeur, tenu) in [(juste, true), (trop, false)] {
            let pose = avec(texte("t"), "/contenu/style", avec(style_plein(), place, valeur.clone()));
            let mots = avec(style_des_mots(), place, valeur.clone());
            assert_eq!((passe(json!({ "quoi": "poser_dessus", "dessus": pose, "rang": null })), des_sous_titres(mots)), (tenu, tenu), "{place} à {valeur}");
        }
    }
}

fn des_sous_titres(style: Value) -> bool {
    let tenus = [tient(avec(plein(), "/sous_titres/style", style.clone())), passe(json!({ "quoi": "style_sous_titres", "style": style, "hauteur": 0.2, "mot_par_mot": false }))];
    assert_eq!(tenus[0], tenus[1]);
    tenus[0]
}

#[test]
fn ce_que_font_les_mots_s_arrete_a_sa_borne() {
    for (place, valeur, tenu) in [
        ("/mots_affiches", json!(1), true), ("/mots_affiches", json!(MOTS_AFFICHES_MAX), true), ("/mots_affiches", json!(null), true), ("/mots_affiches", json!(0), false), ("/mots_affiches", json!(MOTS_AFFICHES_MAX + 1), false),
        ("/accent/couleur", json!(null), true), ("/accent/couleur", json!("jaune"), false), ("/accent/cadre", json!("#12345"), false), ("/accent", json!({ "agrandi": true }), true),
    ] {
        assert_eq!(des_sous_titres(avec(style_des_mots(), place, valeur.clone())), tenu, "{place} à {valeur}");
    }
}

#[test]
fn seul_un_texte_arrive_par_ses_lettres_ou_ses_mots() {
    for sorte in ["lettres", "mots", "flou", "monter", "descendre", "ouvrir", "tourner"] {
        for sens in ["/arrivee", "/depart"] {
            let vus = [texte("t"), image("i")].map(|un| passe(json!({ "quoi": "poser_dessus", "dessus": avec(un, sens, sorte), "rang": null })));
            assert_eq!(vus, [true, !matches!(sorte, "lettres" | "mots")], "{sens} : {sorte}");
        }
    }
}

#[test]
fn un_sous_titre_a_ses_mots_a_leur_place() {
    let trop_long = "a".repeat(SOUS_TITRE_CARACTERES + 1);
    for (place, juste, trop) in [
        ("/debut_s", json!(1.0), json!(2.0)), ("/fin_s", json!(2.0), json!(MEDIA_MAX_S + 0.1)), ("/mots/0/debut_s", json!(1.5), json!(0.9)), ("/mots/0/fin_s", json!(1.5), json!(2.1)),
        ("/mots/0/texte", json!(trop_long[1..]), json!(trop_long)), ("/mots/0/texte", json!("semis"), json!("se\nmis")), ("/mots", json!([{ "debut_s": 1.0, "fin_s": 1.0, "texte": "a" }]), json!([])),
    ] {
        for (valeur, tenu) in [(juste, true), (trop, false)] {
            let une = avec(phrase("p2", 1.0), place, valeur.clone());
            let vues = [tient(avec(plein(), "/sous_titres/medias/0/phrases/1", une.clone())), passe(json!({ "quoi": "poser_phrase", "media": "film", "phrase": une })), passe(json!({ "quoi": "poser_phrases", "media": "film", "phrases": [une] }))];
            assert_eq!(vues, [tenu; 3], "{place} à {valeur}");
        }
    }
    for phrases in [[phrase("p2", 1.0), phrase("p1", 0.0)], [phrase("p", 0.0), phrase("p", 1.0)]] {
        assert!(!tient(avec(plein(), "/sous_titres/medias/0/phrases", json!(phrases))) && !passe(json!({ "quoi": "poser_phrases", "media": "film", "phrases": phrases })));
    }
    for (hauteur, tenu) in [(0.0, true), (1.0, true), (1.1, false), (-0.1, false)] {
        assert_eq!((tient(avec(plein(), "/sous_titres/hauteur", hauteur)), passe(json!({ "quoi": "style_sous_titres", "style": style(), "hauteur": hauteur, "mot_par_mot": true }))), (tenu, tenu));
    }
    assert!(!tient(avec(plein(), "/sous_titres/style/taille", 9.0)));
}

#[test]
fn textes_images_et_sous_titres_se_comptent() {
    let dessus = |une: fn(&str) -> Value, nombre: usize| avec(plein(), "/dessus", (0..nombre).map(|i| une(&format!("n{i}"))).collect::<Vec<_>>());
    assert!(tient(dessus(texte, TEXTES_MAX)) && !tient(dessus(texte, TEXTES_MAX + 1)));
    assert!(tient(dessus(image, IMAGES_DESSUS_MAX)) && !tient(dessus(image, IMAGES_DESSUS_MAX + 1)));
    let phrases = |nombre: usize| (0..nombre).map(|i| phrase(&format!("n{i}"), i as f64 / 10.0)).collect::<Vec<_>>();
    let en_deux = |nombre: usize| json!([{ "media": "film", "phrases": phrases(SOUS_TITRES_MAX - 1) }, { "media": "air", "phrases": phrases(nombre) }]);
    assert!(tient(avec(plein(), "/sous_titres/medias", en_deux(1))) && !tient(avec(plein(), "/sous_titres/medias", en_deux(2))));
    assert!(passe(json!({ "quoi": "poser_phrases", "media": "film", "phrases": phrases(SOUS_TITRES_MAX) })) && !passe(json!({ "quoi": "poser_phrases", "media": "film", "phrases": phrases(SOUS_TITRES_MAX + 1) })));
}

#[test]
fn rien_par_dessus_ne_designe_ce_qui_n_y_est_pas() {
    for (place, valeur) in [("/dessus/0/id", "a"), ("/dessus/1/id", "t"), ("/dessus/1/contenu/media", "absent"), ("/dessus/1/contenu/media", "air")] {
        assert!(!tient(avec(plein(), place, valeur)), "{place} : {valeur}");
    }
    let deux_fois = json!([{ "media": "film", "phrases": [] }, { "media": "film", "phrases": [] }]);
    assert!(!tient(avec(plein(), "/sous_titres/medias", deux_fois)));
    let sans_plan: Montage = from_value(avec(plein(), "/plans", json!([]))).unwrap();
    assert_eq!(sans_plan.duree_s(), 2.0);
}
