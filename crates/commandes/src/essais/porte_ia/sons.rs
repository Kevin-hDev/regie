//! Les sons des dossiers, par une IA : les lire est libre, les prendre et choisir l'usage d'un dossier suivent les cases.
use super::super::collection::son;
use super::lots::agir;
use super::*;
use regie_formats::bornes::{IA_LIGNE_OCTETS, SONS_PAGE};
use regie_formats::DroitIa;

#[test]
fn une_ia_lit_les_sons_et_ne_les_prend_qu_avec_la_case() {
    let banc = Banc::sans_source();
    banc.poser("sons/pluie.wav", son(1), 1);
    let lieu = banc.chemin("sons");
    let porte = Porte::ouverte(banc);
    let ajouter = json!({ "type": "ajouter_source", "lieu": lieu, "nom": "Sons", "decoupe": "fichier", "usage": "sons" });
    porte.refuser(&[DroitIa::Dossiers]);
    let phrase = porte.une(ajouter.clone()).unwrap_err();
    assert!(phrase.contains("désigner des dossiers"), "{phrase}");
    porte.refuser(&[DroitIa::Fabriquer]);
    assert_eq!(porte.une(ajouter).unwrap()["ajoutees"], 0);

    let lus = porte.une(json!({ "type": "sons_trouves" })).unwrap();
    assert_eq!((&lus["total"], &lus["sons"][0]["rayon"]), (&json!(1), &json!("bruitage")));
    let prendre = json!({ "type": "prendre_sons", "rayon": "bruitage", "sons": [{ "source": lus["sons"][0]["source"], "chemin": lus["sons"][0]["chemin"] }] });
    let phrase = porte.une(prendre.clone()).unwrap_err();
    assert!(phrase.contains("L'utilisateur ne laisse pas son IA"), "{phrase}");
    porte.refuser(&[]);
    assert_eq!(porte.une(prendre).unwrap()["ajoutes"].as_array().unwrap().len(), 1);
    assert_eq!(porte.une(json!({ "type": "sons_trouves" })).unwrap()["total"], 0);
}

/// Des noms très longs, comme en donnent les banques de sons.
#[test]
fn une_page_entiere_tient_dans_une_reponse() {
    let banc = Banc::sans_source();
    let dossier = format!("sons/{}/{}", "Été ".repeat(35).trim(), "forêt ".repeat(30).trim());
    (0..SONS_PAGE + 1).for_each(|n| banc.poser(&format!("{dossier}/{} {n}.wav", "goutte ".repeat(30).trim()), "x", 1));
    banc.ajouter_sons("sons");
    let porte = Porte::ouverte(banc);
    let lu = porte.lire(agir("Chercher un son", vec![json!({ "type": "sons_trouves" })]));
    assert_eq!(lu["actions"][0]["donnees"]["sons"].as_array().unwrap().len(), SONS_PAGE, "{lu}");
    assert!(lu.to_string().len() < IA_LIGNE_OCTETS);
}

#[test]
fn retirer_un_son_de_la_liste_suit_la_case_retirer() {
    let banc = Banc::sans_source();
    banc.poser("sons/pluie.wav", son(1), 1);
    banc.ajouter_sons("sons");
    let source = banc.sources()[0].id.clone();
    let porte = Porte::ouverte(banc);
    porte.refuser(&[DroitIa::Retirer]);
    let phrase = porte.une(json!({ "type": "retirer_sons_trouves", "sons": [{ "source": source, "chemin": "pluie.wav" }] })).unwrap_err();
    assert!(phrase.contains("L'utilisateur ne laisse pas son IA"), "{phrase}");
}
