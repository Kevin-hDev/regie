//! Retirer un son de la liste des sons trouvés : son fichier reste, et la liste s'en souvient.
use super::collection::son;
use super::historique::basculer;
use super::*;
use regie_formats::bornes::SONS_TROUVES_MAX;
use regie_formats::CodeErreur;

/// Une source de trois sons, dont deux dans « Nature ».
fn jardin() -> (Banc, String) {
    let banc = Banc::sans_source();
    for (rang, chemin) in ["Nature/orage.wav", "Nature/pluie.wav", "cloche.wav"].into_iter().enumerate() {
        banc.poser(&format!("sons/{chemin}"), son(rang as u8 + 1), 1);
    }
    banc.ajouter_sons("sons");
    let id = banc.sources()[0].id.as_str().to_owned();
    (banc, id)
}

fn retirer(banc: &Banc, source: &str, chemins: &[&str]) -> Result<Reponse, Erreur> {
    let sons: Vec<Value> = chemins.iter().map(|c| json!({ "source": source, "chemin": c })).collect();
    banc.agir(json!({ "type": "retirer_sons_trouves", "sons": sons }))
}

fn comptes(banc: &Banc) -> Option<u32> {
    banc.demarrage().atelier.unwrap().sources[0].sons
}

#[test]
fn retire_il_ne_revient_pas_et_l_annulation_le_ramene_sans_toucher_au_fichier() {
    let (mut banc, source) = jardin();
    let avant = banc.photo("sons");
    retirer(&banc, &source, &["Nature/pluie.wav"]).unwrap();
    let lu = banc.sons_trouves(json!({}));
    assert_eq!((banc.chemins_trouves(), comptes(&banc)), (vec!["Nature/orage.wav".into(), "cloche.wav".into()], Some(2)));
    assert_eq!((lu.retires.len(), lu.retires[0].sons), (1, 1));
    banc.relancer();
    banc.relire();
    assert_eq!(banc.chemins_trouves(), ["Nature/orage.wav", "cloche.wav"]);
    basculer(&banc, "annuler");
    assert_eq!((banc.chemins_trouves().len(), comptes(&banc)), (3, Some(3)));
    assert_eq!(banc.photo("sons"), avant);
}

#[test]
fn un_sous_dossier_part_d_un_coup_et_tout_se_remet() {
    let (banc, source) = jardin();
    retirer(&banc, &source, &["Nature"]).unwrap();
    assert_eq!(banc.chemins_trouves(), ["cloche.wav"]);
    banc.ok(json!({ "type": "rendre_sons_trouves", "source": source }));
    assert_eq!(banc.chemins_trouves().len(), 3);
    assert!(banc.sons_trouves(json!({})).retires.is_empty());
    basculer(&banc, "annuler");
    assert_eq!(banc.chemins_trouves(), ["cloche.wav"]);
}

#[test]
fn ni_un_son_inconnu_ni_un_retire_ne_se_prend_ou_ne_se_retire() {
    let (banc, source) = jardin();
    assert_eq!(code(retirer(&banc, &source, &["absent.wav"])), CodeErreur::Introuvable);
    assert_eq!(code(retirer(&banc, "autre", &["cloche.wav"])), CodeErreur::Introuvable);
    retirer(&banc, &source, &["cloche.wav"]).unwrap();
    let prendre = json!({ "type": "prendre_sons", "rayon": "bruitage", "sons": [{ "source": source, "chemin": "cloche.wav" }] });
    assert_eq!(code(banc.agir(prendre)), CodeErreur::Introuvable);
}

#[test]
fn un_son_deja_dans_la_bibliotheque_y_reste() {
    let (banc, source) = jardin();
    banc.ajouter_elements("bruitage", &["sons/cloche.wav"]);
    retirer(&banc, &source, &["cloche.wav"]).unwrap();
    assert_eq!(banc.ranges(), ["Bruitages/cloche.wav"]);
}

#[test]
fn retire_il_ne_prend_plus_de_place_parmi_les_cinq_mille() {
    let banc = Banc::sans_source();
    (0..=SONS_TROUVES_MAX).for_each(|n| banc.poser(&format!("sons/{n:04}.wav"), "x", 1));
    banc.ajouter_sons("sons");
    let compte = || {
        let vus = banc.sons_trouves(json!({}));
        (vus.total as usize, vus.tronque)
    };
    assert_eq!(compte(), (SONS_TROUVES_MAX, true));
    let source = banc.sources()[0].id.as_str().to_owned();
    retirer(&banc, &source, &["0000.wav"]).unwrap();
    banc.relire();
    assert_eq!(compte(), (SONS_TROUVES_MAX, false));
}

#[test]
fn le_compte_ne_dit_que_les_retires_que_la_liste_pourrait_montrer() {
    let (banc, source) = jardin();
    retirer(&banc, &source, &["Nature/pluie.wav"]).unwrap();
    assert!(banc.sons_trouves(json!({ "recherche": "cloche" })).retires.is_empty());
    std::fs::rename(banc.chemin("sons/Nature/pluie.wav"), banc.chemin("sons/Nature/averse.wav")).unwrap();
    banc.relire();
    assert!(banc.sons_trouves(json!({})).retires.is_empty());
}

#[test]
fn un_sous_dossier_retire_couvre_aussi_ce_qu_on_y_lit_plus_tard() {
    let (banc, source) = jardin();
    retirer(&banc, &source, &["Nature"]).unwrap();
    banc.poser("sons/Nature/vent.wav", son(4), 1);
    banc.relire();
    assert_eq!((banc.chemins_trouves(), comptes(&banc)), (vec!["cloche.wav".into()], Some(1)));
    let prendre = json!({ "type": "prendre_sons", "rayon": "bruitage", "sons": [{ "source": source, "chemin": "Nature/vent.wav" }] });
    assert_eq!(code(banc.agir(prendre)), CodeErreur::Introuvable);
    banc.ok(json!({ "type": "rendre_sons_trouves", "source": source }));
    assert_eq!(banc.chemins_trouves().len(), 4);
}
