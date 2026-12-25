//! Une coupure à chaque pas durable : les paroles d'avant ou celles d'après, jamais un mélange, et l'historique qui va avec.
use super::*;
use crate::ecriture::coupure;
use crate::essais::coupures::couper;
use crate::essais::historique::actions;
use crate::paroles::{lire_l_ecoute, Ecoute};

/// Ce qui est gardé, sans les identifiants, qui changent d'un essai à l'autre.
fn etat(banc: &Banc) -> Vec<String> {
    let id = banc.videos()[0].id.clone();
    let Reponse::Paroles(vues) = banc.ok(json!({ "type": "paroles", "video": id })) else { unreachable!() };
    vues.ecoute.into_iter().flat_map(|e| e.phrases).map(|p| p.texte()).collect()
}

/// Plus court qu'une écoute par le registre : les coupures d'essai ne valent que sur ce fil.
fn finir(banc: &Banc, id: &Id, octets: &[u8]) -> Result<(), Erreur> {
    Ecoute::de(&banc.regie, id.clone(), None).finir_avec(lire_l_ecoute(octets, &[], 2.0).unwrap())
}

#[test]
fn une_ecoute_s_ecrit_tout_ou_rien() {
    let mut fini = false;
    for pas in 0..60 {
        let mut scene = Scene::prete();
        finir(&scene.banc, &scene.id, &deux_phrases()).unwrap();
        let neuves = resultat("fr", &[(0, 1000, &[(b" Neuve.", 0, 1000)])]);
        coupure::apres(Some(pas));
        let rendu = finir(&scene.banc, &scene.id, &neuves);
        coupure::apres(None);
        scene.banc.relancer();
        let ecrites = etat(&scene.banc) == ["Neuve."];
        assert!(ecrites || etat(&scene.banc) == ["Bonjour à tous.", "On plante des radis."], "à moitié au pas {pas}");
        assert_eq!(actions(&scene.banc, Some(&scene.id)).len(), if ecrites { 2 } else { 1 }, "pas {pas}");
        if rendu.is_ok() {
            assert!(ecrites && pas > 3, "trop peu de pas coupés : {pas}");
            fini = true;
            break;
        }
    }
    assert!(fini, "l'écoute ne s'écrit jamais");
}

#[test]
fn une_correction_et_son_annulation_se_font_tout_ou_rien() {
    let corrigeable = || {
        let scene = Scene::prete();
        finir(&scene.banc, &scene.id, &deux_phrases()).unwrap();
        scene
    };
    let corriger = || {
        let scene = corrigeable();
        let phrase = scene.ecoute().phrases.remove(0);
        let demande = json!({ "type": "corriger_phrase", "video": scene.id, "phrase": phrase.id, "avant": phrase.texte(), "texte": "Salut." });
        (scene.banc, demande)
    };
    let nombre = |banc: &Banc| actions(banc, Some(&banc.videos()[0].id)).len();
    assert!(couper(corriger, etat, |banc, faite| assert_eq!(nombre(banc), if faite { 2 } else { 1 })) > 3);
    let annuler = || {
        let scene = corrigeable();
        scene.corriger(0, "Salut.").unwrap();
        (scene.banc, json!({ "type": "annuler", "action": null }))
    };
    let annulee = |banc: &Banc| actions(banc, Some(&banc.videos()[0].id))[0].annulee;
    assert!(couper(annuler, etat, |banc, faite| assert_eq!(annulee(banc), faite)) > 3);
}
