//! Une coupure à chaque pas durable : le montage d'avant ou celui d'après, jamais un mélange, et l'historique qui va avec.
use super::changer::resume_juste;
use super::*;
use crate::ecriture::coupure;
use crate::essais::coupures::couper;
use crate::essais::historique::{actions, basculer};

/// Ce qui est gardé, sans les identifiants, qui changent d'un essai à l'autre. `None` : pas de montage.
fn etat(banc: &Banc) -> Option<(Vec<(String, f64)>, usize)> {
    let videos = banc.videos();
    let id = &videos.first()?.id;
    match lire(banc, id) {
        MontageLu::Ouvert { vu } => Some((plans(&vu.montage).into_iter().map(|(id, duree)| (id.to_owned(), duree)).collect(), vu.montage.sons().count())),
        MontageLu::Aucun {} => None,
        autre => unreachable!("{autre:?}"),
    }
}

fn nombre(banc: &Banc) -> usize {
    banc.videos().first().map_or(0, |v| actions(banc, Some(&v.id)).len())
}

#[test]
fn un_changement_et_son_annulation_se_font_tout_ou_rien() {
    let changements = json!([{ "quoi": "retirer_plan", "id": "a" }, poser_son("p", "n", "pas", 1.0)]);
    let changer = || {
        let scene = Scene::montee();
        let demande = scene.demande("retirer", changements.clone());
        (scene.banc, demande)
    };
    // L'entrée d'historique existe si, et seulement si, le changement est fait.
    let pas = couper(changer, etat, |banc, fait| assert_eq!(nombre(banc), if fait { 3 } else { 2 }));
    assert!(pas >= 6, "trop peu de pas coupés : {pas}");
    let annuler = || {
        let scene = Scene::montee();
        scene.changer("retirer", changements.clone()).unwrap();
        (scene.banc, json!({ "type": "annuler", "action": null }))
    };
    couper(annuler, etat, |banc, faite| assert_eq!(actions(banc, Some(&banc.videos()[0].id))[0].annulee, faite));
}

/// Sans redémarrer : ce que Régie sait du montage suit ce que la reprise vient de finir.
#[test]
fn apres_une_coupure_le_resume_suit_le_fichier() {
    let coupe = |pas: &u32| {
        let scene = Scene::montee();
        let demande = scene.demande("retirer", json!([{ "quoi": "retirer_plan", "id": "a" }]));
        coupure::apres(Some(*pas));
        let resultat = scene.banc.agir(demande);
        coupure::apres(None);
        resume_juste(&scene);
        resultat.is_err()
    };
    let pas = (0..200).take_while(coupe).count();
    assert!((6..200).contains(&pas), "pas coupés : {pas}");
}

/// Jamais une fiche sans le montage demandé avec elle, ni un montage sans sa fiche.
#[test]
fn une_creation_et_son_annulation_vont_ensemble() {
    let seuls = |banc: &Banc| {
        let Ok(lus) = fs::read_dir(banc.chemin("Regie/Données de Régie/montages")) else { return };
        let montages: Vec<_> = lus.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        let fiches: Vec<_> = banc.videos().into_iter().map(|v| format!("{}.json", v.id)).collect();
        assert_eq!(montages, fiches);
    };
    let creer = || {
        let banc = Banc::sans_source();
        let demande = avec(demande(&banc, "Les semis"), json!({ "montage": true }));
        (banc, demande)
    };
    couper(creer, etat, |banc, _| seuls(banc));
    let annuler = || (Scene::nue().banc, json!({ "type": "annuler", "action": null }));
    couper(annuler, etat, |banc, _| seuls(banc));
}

/// Les pistes sont dans la fiche ou dans le montage, jamais aux deux endroits, jamais nulle part.
#[test]
fn les_pistes_ne_se_perdent_ni_ne_se_doublent_quand_on_monte() {
    let ou = |banc: &Banc| (banc.fiche(&banc.videos()[0].id).musique.pistes.len(), etat(banc).map(|(_, sons)| sons));
    let pret = || {
        let banc = Banc::sans_source();
        let id = crate::essais::creer_video::creer(&banc, "Les semis");
        ranger_un_son(&banc, "air", Rayon::Musique, 60.0);
        banc.regler(&id, "ajouter", json!([crate::essais::musique::piste("p", vec![partie("a", "air")])])).unwrap();
        (banc, json!({ "type": "monter", "video": id }))
    };
    couper(pret, ou, |banc, monte| assert_eq!(ou(banc), if monte { (0, Some(1)) } else { (1, None) }));
    let annuler = || {
        let (banc, monter) = pret();
        banc.ok(monter);
        basculer(&banc, "annuler");
        (banc, json!({ "type": "retablir", "action": null }))
    };
    couper(annuler, ou, |_, _| {});
}
