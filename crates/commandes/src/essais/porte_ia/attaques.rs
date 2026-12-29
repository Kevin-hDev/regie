//! Un programme de cet ordinateur qui n'a pas lu `porte.json`, ou qui l'a lu et abuse.
use super::*;
use regie_formats::bornes::{IA_LECTURE_S, IA_LIGNE_OCTETS};
use std::time::Instant;

const DEMANDE: &str = r#"{"type":"lire_idees"}"#;

fn lettre(jeton: &str) -> String {
    format!("{{\"version\":{VERSION_PORTE_IA},\"jeton\":\"{jeton}\",\"demande\":{DEMANDE}}}\n")
}

#[test]
fn sans_le_jeton_personne_n_obtient_un_mot_et_la_porte_sert_la_suivante() {
    let porte = Porte::ouverte(Banc::pret());
    let AdressePorte { port, jeton, .. } = porte.adresse();
    let presque = format!("{}{}", &jeton[..31], if jeton.ends_with('0') { '1' } else { '0' });
    let navigateur = format!("POST / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\n\r\n{}", lettre(&jeton).len(), lettre(&jeton));
    let essais = [
        lettre(""),
        lettre(&presque),
        lettre(&jeton[..31]),
        lettre(&jeton.to_uppercase()),
        lettre(&jeton).replace("\"jeton\":\"", "\"jeton\":\"\",\"jeton\":\""),
        lettre(&jeton).replace("{\"version\"", "{\"plus\":1,\"version\""),
        format!("{{\"demande\":{DEMANDE}}}\n"),
        "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n".into(),
        navigateur,
        "\n".into(),
        "[".repeat(100_000) + "\n",
        "\u{0}\u{0}\n".into(),
    ];
    for essai in &essais {
        assert!(envoyer(port, essai.as_bytes()).is_empty(), "{:.60}", essai);
        assert!(ecouter_apres(relier(port), essai.as_bytes()).is_empty(), "à la place du salut : {:.60}", essai);
    }
    assert_eq!(porte.vue().derniere_le, None, "aucune n'a compté comme une demande");
    let journal = fs::read_to_string(porte.chemin("ordi/journal.jsonl")).unwrap();
    assert!(!journal.contains(&jeton) && !journal.contains("ia_"), "{journal}");
    assert!(!envoyer(port, lettre(&jeton).as_bytes()).is_empty());
}

/// Sans quoi un autre programme, sur le port d'une Régie disparue, recevrait la demande et y répondrait.
#[test]
fn regie_prouve_qu_elle_a_le_jeton_sans_le_dire() {
    let porte = Porte::ouverte(Banc::pret());
    let AdressePorte { port, jeton, .. } = porte.adresse();
    let preuve = |salut: &str| String::from_utf8(ecouter_apres(relier(port), salut.as_bytes())).unwrap();
    let rendue = preuve("{\"hasard\":\"a\"}\n\n");
    assert_eq!(rendue, format!("{{\"preuve\":\"{}\"}}\n", regie_formats::preuve(&jeton, "a")));
    assert_ne!(rendue, preuve("{\"hasard\":\"b\"}\n\n"));
    assert!(!rendue.contains(&jeton));
    assert!(preuve(&format!("{{\"hasard\":\"{}\"}}\n\n", "a".repeat(200))).is_empty(), "trop long");
    // Un salut et sa lettre dans le même envoi : rien ne se perd entre les deux.
    assert!(preuve(&format!("{SALUT}{}", lettre(&jeton))).contains("donnees"));
}

#[test]
fn des_poupees_russes_ne_font_pas_tomber_regie() {
    let porte = Porte::ouverte(Banc::pret());
    let AdressePorte { port, jeton, .. } = porte.adresse();
    let piege = lettre("").replace(DEMANDE, &crate::essais::fabrique::poupees_russes());
    assert!(piege.len() < IA_LIGNE_OCTETS, "coupée avant d'être lue : {}", piege.len());
    assert!(envoyer(port, piege.as_bytes()).is_empty());
    assert!(!envoyer(port, lettre(&jeton).as_bytes()).is_empty(), "la porte sert encore");
}

#[test]
fn une_ligne_sans_fin_ou_trop_longue_est_coupee_sans_attendre() {
    let porte = Porte::ouverte(Banc::pret());
    let AdressePorte { port, jeton, .. } = porte.adresse();
    let debut = Instant::now();
    let remplie = |octets: usize| {
        let vide = lettre(&jeton);
        let ligne = vide.replace("\n", &format!("{}\n", " ".repeat(octets + 1 - vide.len())));
        assert_eq!(ligne.len(), octets + 1);
        envoyer(port, ligne.as_bytes())
    };
    assert!(!remplie(IA_LIGNE_OCTETS).is_empty(), "juste à la limite");
    assert!(remplie(IA_LIGNE_OCTETS + 1).is_empty());
    assert!(envoyer(port, &vec![b'a'; 8 * IA_LIGNE_OCTETS]).is_empty());
    assert!(debut.elapsed() < Duration::from_secs(IA_LECTURE_S), "{:?}", debut.elapsed());
}

#[test]
fn muette_ou_goutte_a_goutte_une_connexion_rend_la_place() {
    let porte = Porte::ouverte(Banc::pret());
    let port = porte.adresse().port;
    let _muette = relier(port);
    let (debut, mut lente) = (Instant::now(), relier(port));
    let goutte = std::thread::spawn(move || {
        // Un octet de temps en temps : chacun, pris seul, arrive bien avant le délai.
        while debut.elapsed() < Duration::from_secs(4 * IA_LECTURE_S) && lente.write_all(b" ").is_ok() {
            std::thread::sleep(Duration::from_millis(200));
        }
        debut.elapsed()
    });
    let AdressePorte { port, jeton, .. } = porte.adresse();
    let mut flux = relier(port);
    flux.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    flux.write_all(format!("{SALUT}{}", lettre(&jeton)).as_bytes()).unwrap();
    let mut recu = String::new();
    flux.read_to_string(&mut recu).unwrap();
    assert!(recu.contains("donnees"), "{recu}");
    let attendu = Duration::from_secs(2 * IA_LECTURE_S);
    assert!(debut.elapsed() < attendu + Duration::from_secs(2), "{:?}", debut.elapsed());
    assert!(goutte.join().unwrap() < attendu + Duration::from_secs(2));
}

/// Les noms viennent de l'erreur de `Action` : une action de plus demain est essayée sans que personne y pense.
#[test]
fn aucune_action_hors_du_tableau_ne_se_demande_par_la_porte() {
    let refus = serde_json::from_value::<Action>(json!({ "type": "?" })).unwrap_err().to_string();
    let actions: Vec<&str> = refus.split('`').skip(3).step_by(2).collect();
    assert!(actions.len() > 80 && actions.contains(&"annuler") && actions.contains(&"revenir_a"), "{actions:?}");
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.retour(&id, "Trop lent").unwrap();
    let porte = Porte::ouverte(banc);
    let photo = || walkdir::WalkDir::new(porte.chemin("Regie")).into_iter().map(Result::unwrap).filter(|e| e.file_type().is_file() && e.file_name() != ".verrou").map(|e| (e.path().to_owned(), fs::read(e.path()).unwrap())).collect::<Vec<_>>();
    let avant = photo();
    // Tous les champs que les actions connaissent, puis aucun : celui de trop n'est pas ce qui les fait refuser.
    let champs = json!({ "video": id, "videos": [id], "etape": { "type": "publiee" }, "titre": "Pris", "action": null, "ouverte": false, "texte": "x", "source": "s", "lieu": "/", "role": "script", "chemin": null });
    let permises = ["lire_texte", "creer_video", "ecrire_legende", "noter_chiffres"];
    // « lire_montage » est aussi une demande de la porte, à elle : ce n'est pas l'action qui passe.
    for nom in actions.iter().filter(|nom| **nom != "lire_montage") {
        for mut demande in [champs.clone(), json!({}), json!({ "video": id }), json!({ "action": null })] {
            demande["type"] = (*nom).into();
            assert_eq!(porte.refus(demande), porte.refus(json!({ "type": "?" })), "{nom}");
        }
    }
    assert!(permises.iter().all(|nom| actions.contains(nom)));
    assert_eq!(photo(), avant);
    assert!(porte.vue().ouverte);
}

#[test]
fn une_demande_mal_formee_ou_d_une_autre_version_se_refuse_sans_detail() {
    let porte = Porte::ouverte(Banc::pret());
    let formes = [
        json!(null), json!([]), json!("lire_idees"), json!({}), json!({ "type": "lire_idees", "plus": 1 }), json!({ "type": "lire_video" }),
        json!({ "type": "lire_video", "video": "../../secret" }), json!({ "type": "lire_videos", "page": -1 }), json!({ "type": "noter_idee", "note": "texte" }),
    ];
    let refus: std::collections::BTreeSet<String> = formes.into_iter().map(|forme| porte.refus(forme)).collect();
    assert_eq!(refus.len(), 1, "{refus:?}");
    let ancienne = AdressePorte { version: VERSION_PORTE_IA + 1, ..porte.adresse() };
    assert!(demander_a(&ancienne, &json!({ "type": "lire_idees" })).unwrap().unwrap_err().contains("version"));
}

#[test]
fn un_refus_de_regie_se_dit_sans_chemin_et_le_journal_ne_garde_que_le_nom() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    for (demande, phrase) in [
        (json!({ "type": "lire_texte", "video": id, "chemin": "../../ordi/porte.json" }), ""),
        (json!({ "type": "lire_texte", "video": id, "chemin": "/etc/hosts" }), ""),
        (json!({ "type": "lire_texte", "video": id, "chemin": "v0/secret.txt" }), "Ce fichier"),
        (json!({ "type": "lire_video", "video": "inconnue" }), "vidéo"),
        (json!({ "type": "chercher", "texte": "bonbon ".repeat(100) }), ""),
        (json!({ "type": "montrer_version", "video": id, "chemin": "../ailleurs.mp4" }), ""),
    ] {
        let refus = porte.refus(demande);
        assert!(refus.contains(phrase) && !refus.contains('/') && !refus.contains("secret"), "{refus}");
    }
    let journal = fs::read_to_string(porte.chemin("ordi/journal.jsonl")).unwrap();
    assert!(journal.contains("LireTexte") && journal.contains("ia_refusee"));
    assert!(!journal.contains("secret") && !journal.contains("bonbon"), "{journal}");
}
