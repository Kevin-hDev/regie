//! Les styles prêts, par leur nom : une IA les donne, les relit, et les repose sans rien changer.
use super::montage_page::*;
use super::*;
use crate::porte_ia::{montage_ecrit::completer, style_pret};
use regie_formats::Action;

const TEXTES: &str = include_str!("../../../../../ecrans/ecrans/montage/styles/stylesDeTexte.json");
const SOUS_TITRES: &str = include_str!("../../../../../ecrans/ecrans/montage/styles/stylesDeSousTitres.json");

fn cles(liste: &str) -> Vec<String> {
    serde_json::from_str::<Vec<Value>>(liste).unwrap().iter().map(|un| un["cle"].as_str().unwrap().into()).collect()
}

fn verifie(changement: Value) -> Result<Value, String> {
    let mut entier = json!({ "type": "changer_montage", "video": "a1", "revision": 1, "geste": "texte", "aimant": true, "changements": [changement] });
    completer(&mut entier);
    let action: Action = serde_json::from_value(entier.clone()).map_err(|e| e.to_string())?;
    action.verifier().map_err(|e| e.message)?;
    Ok(entier["changements"][0].clone())
}

fn titre(style: Value) -> Value {
    json!({ "quoi": "poser_dessus", "rang": null, "dessus": { "id": "titre", "debut_s": 0, "duree_s": 2, "contenu": { "sorte": "texte", "texte": "Semer en mars", "style": style } } })
}

/// Le style d'un texte ou des sous-titres qui viendrait à ne plus se lire viderait la liste sans bruit.
#[test]
fn chaque_style_des_volets_se_lit_ici_et_passe_le_controle() {
    let (textes, sous_titres) = (cles(TEXTES), cles(SOUS_TITRES));
    assert_eq!(style_pret::TEXTES.iter().map(|un| &un.cle).collect::<Vec<_>>(), textes.iter().collect::<Vec<_>>());
    assert_eq!(style_pret::SOUS_TITRES.iter().map(|un| &un.cle).collect::<Vec<_>>(), sous_titres.iter().collect::<Vec<_>>());
    for cle in textes {
        let pose = verifie(titre(json!(cle))).unwrap_or_else(|refus| panic!("{cle} : {refus}"));
        assert!(pose["dessus"]["contenu"]["style"].is_object(), "{cle}");
    }
    for cle in sous_titres {
        let pose = verifie(json!({ "quoi": "style_sous_titres", "style": cle })).unwrap_or_else(|refus| panic!("{cle} : {refus}"));
        assert!(pose["style"].is_object() && pose["hauteur"].is_number() && pose["mot_par_mot"].is_boolean(), "{cle}");
    }
}

/// Aucun champ des listes ne se perd à la lecture : une faute de frappe y passerait inaperçue.
#[test]
fn les_listes_ne_portent_que_des_champs_connus() {
    let nus = |un: &Value| -> Value { un.as_object().unwrap().iter().filter(|(_, v)| !v.is_null() && **v != json!(false)).map(|(nom, v)| (nom.clone(), v.clone())).collect::<serde_json::Map<_, _>>().into() };
    let listes: [(&str, Vec<Value>); 2] = [(TEXTES, style_pret::TEXTES.iter().map(|un| json!(un.style)).collect()), (SOUS_TITRES, style_pret::SOUS_TITRES.iter().map(|un| json!(un.style)).collect())];
    for (liste, lus) in listes {
        for (ecrit, lu) in serde_json::from_str::<Vec<Value>>(liste).unwrap().iter().zip(lus) {
            for (nom, valeur) in nus(&ecrit["style"]).as_object().unwrap() {
                assert!(lu.get(nom).is_some(), "{} : {nom} vaut {valeur} et ne se lit pas", ecrit["cle"]);
            }
        }
    }
}

#[test]
fn un_texte_pose_par_son_nom_se_relit_par_son_nom_et_se_repose_a_l_identique() {
    let porte = porte();
    let video = porte.montee();
    let changer = |changement: Value| porte.changer(&video, porte.montage(&video)["revision"].as_u64().unwrap(), "texte", changement).unwrap();
    changer(titre(json!("machine")));
    let lu = porte.montage(&video)["dessus"][0].clone();
    assert_eq!((&lu["contenu"]["style"], &lu["arrivee"]), (&json!("machine"), &json!("lettres")));

    let mut sans = lu;
    sans["arrivee"] = "aucune".into();
    changer(json!({ "quoi": "poser_dessus", "rang": null, "dessus": sans }));
    let lu = porte.montage(&video)["dessus"][0].clone();
    assert_eq!(lu["arrivee"], "aucune");
    changer(json!({ "quoi": "poser_dessus", "rang": null, "dessus": lu }));
    assert_eq!(porte.montage(&video)["dessus"][0], lu);
}

#[test]
fn les_sous_titres_prennent_le_style_nomme_avec_sa_hauteur_et_ses_mots() {
    let porte = porte();
    let video = porte.montee();
    let changer = |changement: Value| porte.changer(&video, porte.montage(&video)["revision"].as_u64().unwrap(), "sous_titres", changement).unwrap();
    let lus = || porte.montage(&video)["sous_titres"].clone();
    let media = porte.montage(&video)["plans"][0]["media"].clone();
    changer(json!({ "quoi": "poser_phrase", "media": media, "phrase": { "id": "s1", "debut_s": 0.5, "fin_s": 2, "texte": "Semer puis arroser" } }));
    changer(json!({ "quoi": "style_sous_titres", "style": "mot_geant" }));
    assert_eq!((&lus()["style"], &lus()["hauteur"]), (&json!("mot_geant"), &json!(0.42)));
    changer(json!({ "quoi": "style_sous_titres", "style": "machine", "hauteur": 0.3 }));
    assert_eq!((&lus()["style"], &lus()["hauteur"], &lus()["mot_par_mot"]), (&json!("machine"), &json!(0.3), &json!(true)));

    // Retouché, il n'est plus celui de la liste, et se lit en entier.
    let mut retouche = json!(style_pret::SOUS_TITRES[0].style);
    retouche["taille"] = 33.0.into();
    changer(json!({ "quoi": "style_sous_titres", "style": retouche, "hauteur": 0.3, "mot_par_mot": false }));
    assert_eq!(lus()["style"], retouche);
}

#[test]
fn un_nom_inconnu_est_refuse_et_ne_change_rien() {
    let porte = porte();
    let video = porte.montee();
    let revision = porte.montage(&video)["revision"].as_u64().unwrap();
    for changement in [titre(json!("tournesol")), json!({ "quoi": "style_sous_titres", "style": "tournesol", "hauteur": 0.2, "mot_par_mot": false })] {
        let refus = porte.changer(&video, revision, "texte", changement).unwrap_err();
        assert!(refus.contains("tournesol"), "{refus}");
    }
    assert_eq!(porte.montage(&video)["revision"], revision);
}
