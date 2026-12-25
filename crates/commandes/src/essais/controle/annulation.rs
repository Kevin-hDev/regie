//! Douze gestes du contrôle, défaits un à un puis refaits : la fiche et l'atelier repassent par les mêmes états.
use super::super::historique::{basculer, nu};
use super::*;

fn atelier_nu(banc: &Banc) -> String {
    let fiche = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie")).unwrap();
    serde_json::to_string_pretty(&(fiche.comptes, fiche.lecons)).unwrap()
}

#[test]
fn tout_annuler_puis_tout_retablir_repasse_par_les_memes_etats() {
    let (banc, id) = finie(programmes(), "faible.mp4");
    let volume = banc.lecon(json!({ "type": "volume" }));
    banc.regardee(&id);
    attendre("l'erreur revenue", || banc.fiche(&id).lecons_vues.contains(&volume).then_some(()));
    banc.ok(json!({ "type": "annuler", "action": null }));
    banc.ok(json!({ "type": "retablir", "action": null }));
    let photo = |banc: &Banc| (nu(banc, &id), atelier_nu(banc));
    let mut etats = vec![photo(&banc)];
    let mut noms = Vec::new();
    let mut geste = |nom: &str, demande: Value| {
        banc.ok(demande);
        etats.push(photo(&banc));
        noms.push(nom.to_owned());
    };
    geste("volume écarté", json!({ "type": "juger", "video": id, "sujet": sujet("volume"), "verdict": "ecarte", "raison": "exprès" }));
    geste("erreur ajoutée", json!({ "type": "ecrire_lecon", "lecon": null, "consigne": { "phrase": "Le logo", "verification": { "type": "a_regarder" } } }));
    let logo = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie")).unwrap().lecons.pop().unwrap().id;
    geste("erreur notée", json!({ "type": "juger", "video": id, "sujet": Sujet::Lecon { lecon: logo.clone() }, "verdict": "present", "raison": null }));
    geste("compte b", json!({ "type": "changer_comptes", "comptes": [compte("a", &[Reseau::Tiktok, Reseau::Instagram]), compte("b", &[Reseau::Tiktok, Reseau::Youtube])] }));
    geste("destinée à b", json!({ "type": "destiner", "videos": [id], "compte": "b", "sans": ["youtube"] }));
    geste("zones à revoir", json!({ "type": "juger", "video": id, "sujet": sujet("zones"), "verdict": null, "raison": null }));
    geste("zones bonnes", json!({ "type": "juger", "video": id, "sujet": sujet("zones"), "verdict": "bon", "raison": null }));
    geste("erreur corrigée", json!({ "type": "juger", "video": id, "sujet": Sujet::Lecon { lecon: logo.clone() }, "verdict": "bon", "raison": null }));
    geste("compte b supprimé", json!({ "type": "changer_comptes", "comptes": [compte("a", &[Reseau::Tiktok, Reseau::Instagram])] }));
    geste("erreur retirée", json!({ "type": "retirer_lecon", "lecon": logo }));
    geste("retour", json!({ "type": "ajouter_retour", "video": id, "instant_s": 1.0, "texte": "Plus lent", "point": null }));
    geste("retours écartés", json!({ "type": "juger", "video": id, "sujet": sujet("retours"), "verdict": "ecarte", "raison": null }));
    for rang in (0..noms.len()).rev() {
        let passee = basculer(&banc, "annuler");
        assert!(photo(&banc) == etats[rang], "après l'annulation de « {} » ({}), la fiche n'est pas comme avant ce geste :\n{}\n---\n{}", noms[rang], passee.quoi, photo(&banc).0, etats[rang].0);
    }
    for rang in 0..noms.len() {
        let passee = basculer(&banc, "retablir");
        assert!(photo(&banc) == etats[rang + 1], "après avoir rétabli « {} » ({}), la fiche n'est pas comme après ce geste :\n{}\n---\n{}", noms[rang], passee.quoi, photo(&banc).0, etats[rang + 1].0);
    }
}
