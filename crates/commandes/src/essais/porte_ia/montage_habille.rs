//! Le montage habillé par une IA seule, par la vraie porte : trois plans, musique, sous-titres, texte, transition, bruitage fourni,
//! puis une image et un export sans fenêtre.
use super::montage_page::*;
use super::*;
use regie_formats::{EtatTravail, GenreTravail};

#[test]
fn une_ia_habille_trois_plans_et_exporte() {
    let porte = porte();
    let video = porte.montee();
    let dossier = PathBuf::from(porte.lire(json!({ "type": "lire_dossier", "video": video }))["dossier"].as_str().unwrap());
    let lu = porte.montage(&video);
    let (plan, media) = (lu["plans"][0]["id"].clone(), lu["plans"][0]["media"].clone());
    let changer = |geste: &str, changement: Value| {
        let revision = porte.montage(&video)["revision"].as_u64().unwrap();
        porte.changer(&video, revision, geste, changement).unwrap_or_else(|refus| panic!("{geste} : {refus}"))
    };
    changer("couper", json!({ "quoi": "couper_plan", "id": plan, "a_s": 1, "neuf": "b" }));
    changer("couper", json!({ "quoi": "couper_plan", "id": "b", "a_s": 2.5, "neuf": "c" }));

    // Un plan lu se redonne tel quel, avec la seule chose qu'on change.
    let mut premier = porte.montage(&video)["plans"][0].clone();
    premier["transition"] = json!({ "sorte": "fondu", "duree_s": 0.5 });
    changer("transition", json!({ "quoi": "poser_plan", "rang": null, "plan": premier }));
    changer("texte", json!({ "quoi": "poser_dessus", "rang": null, "dessus": { "id": "titre", "debut_s": 0, "duree_s": 2, "contenu": { "sorte": "texte", "texte": "Semer en mars" } } }));
    changer("sous_titres", json!({ "quoi": "poser_phrases", "media": media, "phrases": [{ "id": "s1", "debut_s": 0.5, "fin_s": 2, "texte": "Les semis d'abord" }] }));
    let livres = porte.lire(json!({ "type": "agir", "quoi": "Lire les bruitages", "actions": [{ "type": "lire_bruitages_livres" }] }));
    let pop = livres["actions"][0]["donnees"].as_array().unwrap().iter().find(|b| b["cle"] == "pop").unwrap()["cle"].clone();
    let travail = porte.une(json!({ "type": "ajouter_au_montage", "video": video, "ajouts": [{ "type": "livre", "cle": pop }], "copier": false, "a_s": 1, "remplace": null })).unwrap();
    let fin = porte.fin(&serde_json::from_value(travail["id"].clone()).unwrap());
    assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");

    let lu = porte.montage(&video);
    assert_eq!(lu["plans"].as_array().unwrap().len(), 3);
    assert_eq!(lu["plans"][0]["transition"], json!({ "sorte": "fondu", "duree_s": 0.5 }));
    // Les valeurs de départ ne se lisent pas.
    for nom in ["vitesse", "garder_hauteur", "mouvement", "couleurs", "transition"] {
        assert!(lu["plans"][1].get(nom).is_none(), "{nom} : {}", lu["plans"][1]);
    }
    assert_eq!(lu["dessus"], json!([{ "id": "titre", "debut_s": 0.0, "duree_s": 2.0, "fin_s": 2.0, "contenu": { "sorte": "texte", "texte": "Semer en mars" } }]));
    let phrase = &lu["sous_titres"]["phrases"][0];
    assert_eq!((&phrase["texte"], &phrase["dans_le_media"], &phrase["media"]), (&json!("Les semis d'abord"), &json!([0.5, 2.0]), &media));
    assert!(phrase.get("mots").is_none() && phrase.get("phrase_entiere").is_none(), "{phrase}");
    let sortes: Vec<&Value> = lu["pistes"].as_array().unwrap().iter().map(|p| &p["sorte"]).collect();
    assert_eq!(sortes, [&json!("musique"), &json!("bruitage")]);

    assert_eq!(porte.voir(&video, &[1.0])["instants"], json!([1.0]));

    let mut demande = exporter(&video);
    demande["srt"] = true.into();
    let travail = porte.une(demande).unwrap();
    porte.jouer(GenreTravail::Export);
    let fin = porte.fin(&serde_json::from_value(travail["id"].clone()).unwrap());
    assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");
    assert!(dossier.join("semis-finale.mp4").is_file());
    let srt = fs::read_to_string(dossier.join("semis-finale.srt")).unwrap();
    assert!(srt.contains("Les semis d'abord"), "{srt}");
}

#[test]
fn des_milliers_de_sous_titres_dans_un_seul_plan_se_lisent_par_morceaux() {
    let porte = porte();
    let video = porte.montee();
    ecrire(&porte, &video, |montage| {
        let phrases: Vec<Value> = (0..4_000).map(|i| {
            let de = f64::from(i) / 1000.0;
            json!({ "id": format!("s{i}"), "debut_s": de, "fin_s": de + 0.001, "mots": [{ "debut_s": de, "fin_s": de + 0.001, "texte": "Arrosons les jeunes plants ".repeat(10).trim() }] })
        }).collect();
        montage["sous_titres"]["medias"] = json!([{ "media": montage["plans"][0]["media"], "phrases": phrases }]);
    });
    let (mut de_s, mut lues, mut fois) = (None::<f64>, std::collections::BTreeSet::new(), 0);
    loop {
        let lu = porte.lire(json!({ "type": "lire_montage", "video": video, "de_s": de_s }));
        assert!(lu.to_string().len() < regie_formats::bornes::IA_LIGNE_OCTETS / 2, "{}", lu.to_string().len());
        lues.extend(lu["sous_titres"]["phrases"].as_array().unwrap().iter().map(|p| p["id"].to_string()));
        fois += 1;
        let Some(suite) = lu["suite_a_s"].as_f64() else { break };
        assert!(suite > de_s.unwrap_or(0.0) && fois < 20, "{suite} après {de_s:?}");
        de_s = Some(suite);
    }
    assert!(fois > 1 && lues.len() == 4_000, "{fois} {}", lues.len());
}

#[test]
fn une_phrase_dont_une_coupe_ne_laisse_voir_qu_un_bout_se_lit_aussi_en_entier() {
    let porte = porte();
    let video = porte.montee();
    let lu = porte.montage(&video);
    let (mut plan, media) = (lu["plans"][0].clone(), lu["plans"][0]["media"].clone());
    let phrase = json!({ "id": "a", "debut_s": 0, "fin_s": 4, "texte": "Semons puis arrosons" });
    porte.changer(&video, lu["revision"].as_u64().unwrap(), "sous_titres", json!({ "quoi": "poser_phrase", "media": media, "phrase": phrase })).unwrap();
    plan["duree_s"] = 1.into();
    porte.changer(&video, porte.montage(&video)["revision"].as_u64().unwrap(), "raccourcir", json!({ "quoi": "poser_plan", "rang": null, "plan": plan })).unwrap();
    let vue = porte.montage(&video)["sous_titres"]["phrases"][0].clone();
    assert_eq!((&vue["texte"], &vue["phrase_entiere"]), (&json!("Semons"), &json!("Semons puis arrosons")), "{vue}");
}
