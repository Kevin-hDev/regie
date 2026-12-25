#![allow(clippy::unwrap_used)]
//! Les demandes de la boîte à outils, du ménage et de l'envoi au téléphone.
use regie_formats::*;
use serde_json::{from_value, json, Value};

fn lieu(n: usize) -> Value {
    json!({ "type": "lieu", "lieu": format!("/tmp/film {n}.mp4") })
}

fn du_disque(n: usize) -> Value {
    json!({ "type": "source", "source": "s", "chemin": format!("film {n}.mp4") })
}

fn acceptee(demande: Value) -> bool {
    from_value::<Action>(demande).unwrap().verifier().is_ok()
}

fn avec(outil: Value) -> bool {
    acceptee(json!({ "type": "transformer", "fichiers": [lieu(1)], "outil": outil }))
}

#[test]
fn chaque_outil_reste_dans_ses_bornes() {
    let taille = |octets: u64| json!({ "type": "alleger", "comment": { "type": "taille", "octets": octets } });
    assert!(avec(json!({ "type": "alleger", "comment": { "type": "leger" } })) && avec(taille(bornes::TAILLE_MIN_OCTETS)) && avec(taille(bornes::TAILLE_MAX_OCTETS)));
    assert!(!avec(taille(0)) && !avec(taille(bornes::TAILLE_MIN_OCTETS - 1)) && !avec(taille(bornes::TAILLE_MAX_OCTETS + 1)));
    let volume = |lufs: f64| json!({ "type": "volume", "lufs": lufs });
    assert!(avec(volume(LUFS_DEPART)) && avec(volume(bornes::LUFS_MIN)) && avec(volume(bornes::OUTIL_LUFS_MAX)));
    let trop_fort = json!({ "type": "transformer", "fichiers": [lieu(1)], "outil": volume(bornes::OUTIL_LUFS_MAX + 0.1) });
    assert_eq!(from_value::<Action>(trop_fort).unwrap().verifier().unwrap_err().message, "Donne un volume entre -30 et -10 LUFS.");
    assert!(!avec(volume(bornes::LUFS_MIN - 0.1)) && !avec(volume(0.0)));
    let recadrer = |x: f64, y: f64| json!({ "type": "vertical", "cadrage": { "type": "recadrer", "x": x, "y": y } });
    assert!(avec(recadrer(0.0, 1.0)) && !avec(recadrer(-0.01, 0.5)) && !avec(recadrer(0.5, 1.01)));
    assert!(avec(json!({ "type": "convertir", "vers": "m4a" })) && avec(json!({ "type": "vertical", "cadrage": { "type": "flou" } })));
}

#[test]
fn un_outil_inconnu_ou_tordu_est_refuse() {
    for tordu in [
        json!({ "type": "convertir", "vers": "avi" }), json!({ "type": "convertir", "vers": "mp4", "options": "-i /etc/passwd" }), json!({ "type": "graver" }),
        json!({ "type": "alleger", "comment": { "type": "leger", "crf": 1 } }), json!({ "type": "alleger", "comment": "leger" }), json!({ "type": "volume", "lufs": null }),
    ] {
        assert!(from_value::<Action>(json!({ "type": "transformer", "fichiers": [lieu(1)], "outil": tordu.clone() })).is_err(), "accepté : {tordu}");
    }
}

#[test]
fn un_lot_n_est_ni_vide_ni_trop_grand_ni_en_double() {
    let lot = |fichiers: Vec<Value>| acceptee(json!({ "type": "transformer", "fichiers": fichiers, "outil": { "type": "convertir", "vers": "mp4" } }));
    assert!(!lot(vec![]) && lot((0..bornes::OUTILS_FICHIERS).map(lieu).collect()) && !lot((0..=bornes::OUTILS_FICHIERS).map(lieu).collect()));
    assert!(!lot(vec![lieu(1), lieu(1)]) && !lot(vec![json!({ "type": "lieu", "lieu": "" })]) && !lot(vec![json!({ "type": "video", "video": "v", "chemin": "a\u{0}b" })]));
    let envoi = |fichiers: Vec<Value>| acceptee(json!({ "type": "ouvrir_envoi", "fichiers": fichiers, "legende_de": null }));
    assert!(!envoi(vec![]) && envoi((0..bornes::ENVOI_FICHIERS).map(lieu).collect()) && !envoi((0..=bornes::ENVOI_FICHIERS).map(lieu).collect()));
}

/// Le reste passe par une fiche ou par un dialogue : le jeter abîmerait l'atelier ou surprendrait.
#[test]
fn seul_un_fichier_d_une_source_se_jette() {
    let jeter = |fichiers: Vec<Value>| acceptee(json!({ "type": "jeter", "fichiers": fichiers }));
    assert!(jeter(vec![du_disque(1), du_disque(2)]) && !jeter(vec![]) && !jeter(vec![du_disque(1), du_disque(1)]));
    assert!(jeter((0..bornes::JETER_MAX).map(du_disque).collect()) && !jeter((0..=bornes::JETER_MAX).map(du_disque).collect()));
    for autre in [lieu(1), json!({ "type": "video", "video": "v", "chemin": "a.mp4" }), json!({ "type": "element", "element": "e" }), json!({ "type": "preuve", "element": "e", "preuve": "p" }), json!({ "type": "ouvrage", "travail": "t" })] {
        assert!(!jeter(vec![du_disque(1), autre.clone()]), "accepté : {autre}");
    }
}
