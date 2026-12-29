#![allow(clippy::unwrap_used)]
use regie_formats::*;
use serde_json::{from_value, json, Value};
use std::collections::BTreeSet;

fn accepte(champ: Value) -> bool {
    from_value::<Action>(json!({ "type": "modifier_element", "element": "a", "champ": champ })).unwrap().verifier().is_ok()
}

#[test]
fn chaque_licence_connue_dit_ou_et_quand_elle_a_ete_lue() {
    let uniques: BTreeSet<_> = Licence::TOUTES.into_iter().collect();
    assert_eq!(uniques.len(), Licence::TOUTES.len());
    for licence in Licence::TOUTES {
        let connue = licence.connue();
        assert!(connue.licence == licence && !connue.nom.is_empty() && !connue.resume.is_empty());
        // Un fait sans source serait notre avis.
        assert_eq!(connue.lien.is_some(), connue.lu_le.is_some(), "{licence:?}");
        assert!(connue.lien.is_none_or(|l| l.starts_with("https://")));
        if let Some(code) = licence.code_cc() {
            assert!(connue.lien.unwrap().contains(&format!("/{code}/4.0/")) && connue.citer == Reglee::Oui);
            assert_eq!(connue.commercial == Reglee::Non, code.contains("nc"), "{code}");
            assert_eq!(connue.modifier == Reglee::Non, code.contains("nd"), "{code}");
        }
    }
}

#[test]
fn un_lien_est_en_https_et_d_un_seul_tenant() {
    let lien = |texte: &str| accepte(json!({ "type": "lien", "texte": texte }));
    assert!(lien("") && lien("https://exemple.org/morceau?id=3"));
    for mauvais in ["http://exemple.org", "https://", "javascript:alert(1)", "https://a b", "file:///etc/hosts", " https://a", "https://a\nb"] {
        assert!(!lien(mauvais), "accepté : {mauvais}");
    }
    assert!(!lien(&format!("https://{}", "a".repeat(bornes::LIEN_CARACTERES))));
}

#[test]
fn une_licence_finit_un_jour_qui_existe() {
    let fin = |jour: &str| accepte(json!({ "type": "licence", "licence": { "licence": "abonnement", "fin": jour } }));
    assert!(fin("2027-01-31") && fin("2028-02-29") && fin("2000-02-29"));
    for mauvais in ["2027-02-29", "2100-02-29", "2027-13-01", "2027-00-10", "2027-04-31", "2027-1-1", "31/01/2027", "2027-01-3é", "", "2027-01-31T00:00:00Z"] {
        assert!(!fin(mauvais), "accepté : {mauvais}");
    }
}

#[test]
fn une_licence_autre_porte_un_nom_et_la_version_cc_vaut_quatre_par_defaut() {
    assert!(!accepte(json!({ "type": "licence", "licence": { "licence": "autre" } })));
    assert!(accepte(json!({ "type": "licence", "licence": { "licence": "autre", "precision": "Licence maison" } })));
    assert!(accepte(json!({ "type": "licence", "licence": null })));
    let notee: LicenceNotee = from_value(json!({ "licence": "cc_by" })).unwrap();
    assert_eq!(notee.version_cc.numero(), "4.0");
    assert_eq!(from_value::<LicenceNotee>(json!({ "licence": "cc_by", "version_cc": "3.0" })).unwrap().version_cc, VersionCc::Trois);
}

#[test]
fn les_etiquettes_sont_courtes_et_peu_nombreuses() {
    let etiquettes = |liste: Vec<String>| accepte(json!({ "type": "etiquettes", "etiquettes": liste }));
    assert!(etiquettes(vec![]) && etiquettes(vec!["calme".into(), "é".repeat(bornes::ETIQUETTE_CARACTERES)]));
    assert!(!etiquettes(vec![" ".into()]) && !etiquettes(vec!["é".repeat(bornes::ETIQUETTE_CARACTERES + 1)]));
    assert!(!etiquettes((0..=bornes::ETIQUETTES_MAX).map(|n| n.to_string()).collect()));
}

fn element() -> Element {
    from_value(json!({
        "version": 1, "id": "a", "revision": 1, "rayon": "musique", "titre": "T", "fichier": "T.mp3", "empreinte": "e", "octets": 3,
        "cree_le": "2026-12-25T03:00:00Z", "modifie_le": "2026-12-25T03:00:00Z", "venu_du_futur": 1
    })).unwrap()
}

#[test]
fn un_element_ancien_se_lit_et_ses_plafonds_tiennent() {
    let lu = element();
    assert!(lu.licence.is_none() && lu.content_id == ContentId::Inconnu && lu.verifier().is_ok());
    let preuve = Preuve { id: "p".to_owned().try_into().unwrap(), nom: "facture.pdf".into(), fichier: "p.pdf".into(), empreinte: "e".into(), octets: 1, ajoutee_le: "x".into() };
    assert!(Element { preuves: vec![preuve.clone(); bornes::PREUVES_MAX], ..element() }.verifier().is_ok());
    assert!(Element { preuves: vec![preuve; bornes::PREUVES_MAX + 1], ..element() }.verifier().is_err());
    assert!(Element { titre: "é".repeat(bornes::NOM_CARACTERES + 1), ..element() }.verifier().is_err());
    assert!(Element { credit: "é".repeat(bornes::RETOUR_CARACTERES + 1), ..element() }.verifier().is_err());
}

#[test]
fn on_prend_de_un_a_cinq_cents_sons_jamais_comme_images() {
    let prendre = |rayon: &str, sons: Value| from_value::<Action>(json!({ "type": "prendre_sons", "rayon": rayon, "sons": sons })).is_ok_and(|a| a.verifier().is_ok());
    let son = |chemin: &str| json!({ "source": "a", "chemin": chemin });
    assert!(prendre("voix", json!([son("Prises/01.wav")])) && prendre("musique", json!(vec![son("a.mp3"); bornes::DEPOT_FICHIERS])));
    assert!(!prendre("image", json!([son("a.mp3")])));
    for mauvais in [json!([]), json!(vec![son("a.mp3"); bornes::DEPOT_FICHIERS + 1]), json!([son("")]), json!([son("a\0.mp3")]), json!([son(&"a".repeat(bornes::CHEMIN_CARACTERES + 1))]), json!([{ "source": "a", "chemin": "a.mp3", "lieu": "/tmp" }])] {
        assert!(!prendre("bruitage", mauvais));
    }
}

#[test]
fn les_sons_trouves_se_demandent_sans_rien_preciser() {
    let demande = |action: Value| from_value::<Action>(action).unwrap().verifier();
    demande(json!({ "type": "sons_trouves" })).unwrap();
    demande(json!({ "type": "sons_trouves", "rayon": "voix", "recherche": "é".repeat(bornes::RECHERCHE_CARACTERES), "depuis": 200 })).unwrap();
    demande(json!({ "type": "sons_trouves", "recherche": "é".repeat(bornes::RECHERCHE_CARACTERES + 1) })).unwrap_err();
}
