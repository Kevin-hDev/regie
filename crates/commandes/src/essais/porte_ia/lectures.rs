//! Les lectures : ce qu'elles disent, et ce qu'elles taisent.
use super::*;
use crate::reperes::repere;
use regie_formats::bornes::{IA_LIGNE_OCTETS, IA_RETOURS_MAX, IA_VIDEOS_PAGE};
use regie_formats::{EtatRetour, MotDit, Paroles, Phrase, Retour, VERSION_PAROLES};

/// Un atelier où chaque lecture a quelque chose à dire. Rend la première vidéo, qui porte tout.
fn charge() -> (Porte, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(2).remove(0);
    banc.poser("videos/v0/film.mp4", "faux film", 1);
    banc.poser("videos/v0/script.txt", "On part au lac à l'aube.", 1);
    for (role, chemin) in [("finale", "v0/film.mp4"), ("script", "v0/script.txt")] {
        banc.ok(json!({ "type": "designer", "video": id, "role": role, "chemin": chemin }));
    }
    banc.retour(&id, "Trop lent au lac").unwrap();
    banc.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": "Le lac, enfin" }));
    banc.ok(json!({ "type": "constater", "video": id, "le": "2026-01-05T17:00:00Z", "liens": { "tiktok": "" } }));
    banc.ok(json!({ "type": "noter_chiffres", "video": id, "reseau": "tiktok", "releve": null, "le": "2026-01-06T17:00:00Z", "chiffres": { "vues": 10 } }));
    banc.ok(json!({ "type": "ecrire_idee", "idee": null, "note": { "genre": "idee", "phrase": "Le lac en hiver", "notes": "", "etiquettes": [], "lien": "" } }));
    banc.ok(json!({ "type": "ecrire_lecon", "lecon": null, "consigne": { "phrase": "Pas de lac flou", "verification": { "type": "a_regarder" } } }));
    banc.ok(json!({ "type": "noter_automation", "automation": null, "contenu": { "nom": "La carte du lac", "outil": "ManyChat", "etat": "en_service", "declencheurs": [{ "genre": "commentaire", "mots": ["guide"] }] } }));
    let dit = Phrase { id: nouvel_id(), debut_s: 0.0, fin_s: 1.0, mots: vec![MotDit { debut_s: 0.0, fin_s: 1.0, texte: "Bonjour.".into() }], corrigee: false };
    let repere = repere(&banc.chemin("videos/v0/film.mp4")).unwrap();
    let paroles = Paroles { version: VERSION_PAROLES, revision: 1, video: id.clone(), repere, langue: None, modele: "essai".into(), ecoutees_le: maintenant(), phrases: vec![dit] };
    fs::create_dir_all(banc.chemin("Regie/Données de Régie/paroles")).unwrap();
    fs::write(banc.chemin(&format!("Regie/Données de Régie/paroles/{id}.json")), serde_json::to_vec(&paroles).unwrap()).unwrap();
    (Porte::ouverte(banc), id)
}

/// `lire_dossier` est la seule qui dise où est quelque chose : elle a ses essais dans `dossier.rs`.
#[test]
fn aucune_autre_lecture_ne_rend_d_adresse_de_media_ni_de_dossier_de_l_ordinateur() {
    let (porte, id) = charge();
    let lus: Vec<(Value, &str)> = vec![
        (json!({ "type": "lire_videos" }), "Vidéo 0"),
        (json!({ "type": "lire_video", "video": id }), "v0/film.mp4"),
        (json!({ "type": "lire_retours" }), "Trop lent"),
        (json!({ "type": "lire_texte", "video": id, "chemin": "v0/script.txt" }), "aube"),
        (json!({ "type": "lire_paroles", "video": id }), "Bonjour."),
        (json!({ "type": "lire_erreurs" }), "Pas de lac flou"),
        (json!({ "type": "lire_idees" }), "Le lac en hiver"),
        (json!({ "type": "lire_automations" }), "La carte du lac"),
        (json!({ "type": "lire_chiffres" }), "2026-01-06T17:00:00Z"),
        (json!({ "type": "chercher", "texte": "lac" }), "Le lac en hiver"),
    ];
    // Celle d'un média est `regie://` devant la page, et `m/` avec son jeton dans ce que rend `agir`.
    let adresses = |texte: &str| texte.contains("regie:") || texte.contains("\"m/");
    let racine = porte.dossier.path().file_name().unwrap().to_str().unwrap().to_owned();
    for (demande, attendu) in lus {
        let rendu = porte.lire(demande.clone()).to_string();
        assert!(rendu.contains(attendu), "{demande} : {rendu}");
        assert!(!adresses(&rendu) && !rendu.contains(&racine), "{demande} : {rendu}");
    }
    // L'écran, lui, les reçoit : sans le choix des champs, elles seraient parties.
    let Reponse::Video(ecran) = porte.ok(json!({ "type": "video", "video": id })) else { unreachable!() };
    assert!(adresses(&serde_json::to_string(&ecran).unwrap()));
}

#[test]
fn une_video_se_lit_avec_ses_mots_et_ses_identifiants() {
    let (porte, id) = charge();
    let lue = porte.lire(json!({ "type": "lire_video", "video": id }));
    let fichiers = json!([{ "chemin": "v0/film.mp4", "role": "finale", "duree_s": null }, { "chemin": "v0/script.txt", "role": "script", "duree_s": null }]);
    let mut rendus = lue["fichiers"].as_array().unwrap().clone();
    rendus.sort_by_key(|f| f["chemin"].to_string());
    assert_eq!((&lue["titre"], &lue["etape"], json!(rendus)), (&json!("Vidéo 0"), &json!("À trier"), fichiers));
    assert_eq!(lue["legendes"], json!({ "tiktok": "Le lac, enfin" }));
    let retour = &lue["retours"][0];
    assert_eq!((&retour["texte"], &retour["etat"], &retour["instant_s"]), (&json!("Trop lent au lac"), &json!("ouvert"), &json!(1.5)));
    assert_eq!(lue["sorties"][0]["releves"][0]["chiffres"]["vues"], 10);
    assert!(lue["manques"].as_array().unwrap().iter().all(Value::is_string));
    let seuls = porte.lire(json!({ "type": "lire_retours", "video": id }));
    assert_eq!((&seuls["retours"][0]["retour"], &seuls["retours"][0]["video"], &seuls["reste"]), (&retour["retour"], &json!(id), &json!(0)));
}

#[test]
fn les_videos_se_lisent_par_etape_et_par_page() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(IA_VIDEOS_PAGE + 2);
    let atelier = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap();
    let (liste, etape) = (&atelier.listes[0], &atelier.listes[0].etapes[0]);
    banc.ok(json!({ "type": "classer", "videos": [ids[0]], "etape": { "type": "en_cours", "liste": liste.id, "etape": etape.id } }));
    let porte = Porte::ouverte(banc);
    let lire = |etape: Option<&str>, page: Option<u32>| porte.lire(json!({ "type": "lire_videos", "etape": etape, "page": page }));
    let nombre = |lue: &Value| lue["videos"].as_array().unwrap().len();
    let premiere = lire(None, None);
    assert_eq!((nombre(&premiere), &premiere["page"], &premiere["pages"]), (IA_VIDEOS_PAGE, &json!(1), &json!(2)));
    assert!(premiere["etapes"].as_array().unwrap().contains(&json!(etape.nom)));
    assert_eq!((nombre(&lire(None, Some(2))), nombre(&lire(None, Some(u32::MAX)))), (2, 0));
    let en_cours = lire(Some(&etape.nom), None);
    assert_eq!((nombre(&en_cours), &en_cours["videos"][0]["video"], &en_cours["videos"][0]["etape"]), (1, &json!(ids[0]), &json!(etape.nom)));
    assert_eq!(nombre(&lire(Some("À trier"), Some(2))), 1);
    assert_eq!(nombre(&lire(Some("Abandonnée"), None)), 0);
    assert!(porte.refus(json!({ "type": "lire_videos", "etape": "Nulle part" })).contains("sans étape"));
}

#[test]
fn les_retours_ouverts_viennent_du_plus_ancien_et_le_surplus_se_compte() {
    let mut banc = Banc::pret();
    let ids = banc.poser_fiches(3);
    let par_video = IA_RETOURS_MAX / 2 + 2;
    for (rang, id) in ids.iter().take(2).enumerate() {
        banc.retour(id, "modèle").unwrap();
        banc.ailleurs(id, |fiche| {
            let modele = fiche.retours.remove(0);
            let retour = |i: usize| Retour { id: nouvel_id(), texte: format!("{rang}-{i}"), cree_le: format!("2026-01-01T00:{:02}:{:02}Z", i / 60, i % 60), ..modele.clone() };
            fiche.retours = (0..par_video).map(retour).collect();
            fiche.retours[0].etat = EtatRetour::Fait;
        });
    }
    banc.relancer();
    let porte = Porte::ouverte(banc);
    let lus = porte.lire(json!({ "type": "lire_retours" }));
    let textes: Vec<&str> = lus["retours"].as_array().unwrap().iter().map(|r| r["texte"].as_str().unwrap()).collect();
    assert_eq!((textes.len(), &lus["reste"]), (IA_RETOURS_MAX, &json!(2 * (par_video - 1) - IA_RETOURS_MAX)));
    assert!(textes[..2].iter().all(|t| t.ends_with("-1")), "{:?}", &textes[..2]);
    assert_eq!(porte.lire(json!({ "type": "lire_retours", "video": ids[2] }))["retours"], json!([]));
}

/// Un texte, même fait de signes qui comptent double dans une ligne, passe d'un coup ou se dit coupé.
#[test]
fn un_texte_trop_long_arrive_coupe_et_ne_peut_pas_se_reecrire() {
    let (porte, id) = charge();
    let demande = json!({ "type": "lire_texte", "video": id, "chemin": "v0/script.txt" });
    let court = porte.lire(demande.clone());
    assert_eq!((&court["contenu"], &court["tronque"]), (&json!("On part au lac à l'aube."), &json!(false)));
    assert!(court["empreinte"].is_string());
    fs::write(porte.chemin("videos/v0/script.txt"), "\"\n".repeat(IA_LIGNE_OCTETS / 2)).unwrap();
    let long = porte.lire(demande.clone());
    assert_eq!((&long["tronque"], &long["empreinte"]), (&json!(true), &json!(null)));
    assert!(long["contenu"].as_str().unwrap().len() > IA_LIGNE_OCTETS / 3);
    // Un signe de contrôle en prend six : la réponse entière ne tient pas, et le refus dit quoi demander.
    fs::write(porte.chemin("videos/v0/script.txt"), "\u{1}".repeat(IA_LIGNE_OCTETS / 3)).unwrap();
    assert!(porte.refus(demande).contains("chercher"));
}
