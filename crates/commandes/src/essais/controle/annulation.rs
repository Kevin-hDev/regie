//! Douze gestes du contrôle, défaits un à un puis refaits : la fiche et l'atelier repassent par les mêmes états.
use super::super::historique::{basculer, nu};
use super::*;

fn atelier_nu(banc: &Banc) -> String {
    let fiche = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap();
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
    let mut geste = |nom: &str, _: Reponse| {
        etats.push(photo(&banc));
        noms.push(nom.to_owned());
    };
    geste("volume écarté", banc.juger(&id, &sujet("volume"), Some("ecarte"), Some("exprès")).unwrap());
    geste("erreur ajoutée", banc.ok(json!({ "type": "ecrire_lecon", "lecon": null, "consigne": { "phrase": "Le logo", "verification": { "type": "a_regarder" } } })));
    let logo = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap().lecons.pop().unwrap().id;
    geste("erreur notée", banc.juger(&id, &json!(Sujet::Lecon { lecon: logo.clone() }), Some("present"), None).unwrap());
    geste("compte b", banc.ok(json!({ "type": "changer_comptes", "comptes": [compte("a", &[Reseau::Tiktok, Reseau::Instagram]), compte("b", &[Reseau::Tiktok, Reseau::Youtube])] })));
    geste("destinée à b", banc.ok(json!({ "type": "destiner", "videos": [id], "compte": "b", "sans": ["youtube"] })));
    geste("zones à revoir", banc.juger(&id, &sujet("zones"), None, None).unwrap());
    geste("zones bonnes", banc.juger(&id, &sujet("zones"), Some("bon"), None).unwrap());
    geste("erreur corrigée", banc.juger(&id, &json!(Sujet::Lecon { lecon: logo.clone() }), Some("bon"), None).unwrap());
    geste("compte b supprimé", banc.ok(json!({ "type": "changer_comptes", "comptes": [compte("a", &[Reseau::Tiktok, Reseau::Instagram])] })));
    geste("erreur retirée", banc.ok(json!({ "type": "retirer_lecon", "lecon": logo })));
    geste("retour", banc.ok(json!({ "type": "ajouter_retour", "video": id, "instant_s": 1.0, "texte": "Plus lent", "point": null })));
    geste("retours écartés", banc.juger(&id, &sujet("retours"), Some("ecarte"), None).unwrap());
    for rang in (0..noms.len()).rev() {
        let passee = basculer(&banc, "annuler");
        assert!(photo(&banc) == etats[rang], "après l'annulation de « {} » ({}), la fiche n'est pas comme avant ce geste :\n{}\n---\n{}", noms[rang], passee.quoi, photo(&banc).0, etats[rang].0);
    }
    for rang in 0..noms.len() {
        let passee = basculer(&banc, "retablir");
        assert!(photo(&banc) == etats[rang + 1], "après avoir rétabli « {} » ({}), la fiche n'est pas comme après ce geste :\n{}\n---\n{}", noms[rang], passee.quoi, photo(&banc).0, etats[rang + 1].0);
    }
}
