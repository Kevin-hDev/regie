//! La voix, la musique et les sous-titres d'abord, l'image ensuite : poser une image n'enlève rien et ne raccourcit rien.
use super::export_son::ranger;
use super::preparer::Atelier;
use super::*;
use crate::essais::plateau::programmes;
use crate::montages::phrases_vues;

pub(super) fn sons_seuls() -> Atelier {
    let atelier = Atelier::neuf(programmes());
    let banc = &atelier.scene.banc;
    ranger(banc, "conte", 6.0, "sine=f=440:d=6:r=48000");
    ranger(banc, "fond", 20.0, "sine=f=1000:d=20:r=48000");
    let depart = atelier.scene.montage().plans[0].id.clone();
    let phrases: Vec<Value> = (0..6).map(|rang| {
        let (debut_s, fin_s) = (f64::from(rang), f64::from(rang) + 0.8);
        json!({ "id": format!("p{rang}"), "debut_s": debut_s, "fin_s": fin_s, "corrigee": false, "mots": [{ "texte": "semis", "debut_s": debut_s, "fin_s": fin_s }] })
    }).collect();
    atelier.scene.changer("ajouter", json!([
        { "quoi": "retirer_plan", "id": depart },
        poser_piste("voix", "voix"), poser_son("voix", "v", "conte", 0.0),
        poser_piste("fond", "musique"), poser_son("fond", "m", "fond", 0.0),
        { "quoi": "poser_phrases", "media": "conte", "phrases": phrases },
    ])).unwrap();
    atelier
}

#[test]
fn une_image_posee_sur_des_sons_ne_coupe_et_ne_deplace_rien() {
    let atelier = sons_seuls();
    let avant = atelier.scene.montage();
    assert_eq!((avant.plans.len(), phrases_vues(&avant).len()), (0, 6));
    let photo = atelier.poser_dedans("recolte.png", "-f lavfi -i color=green:s=320x568 -frames:v 1");
    let apres = atelier.entrer(json!([photo]), false, Some(0.0), None).montage;
    assert_eq!((apres.plans.len(), apres.plans[0].duree_s), (1, 3.0));
    // La voix dure six secondes, et mène le montage : l'image n'en montre que trois.
    assert!((apres.duree_s() - 6.0).abs() < 0.05, "{}", apres.duree_s());
    assert_eq!((&apres.pistes, phrases_vues(&apres)), (&avant.pistes, phrases_vues(&avant)));
}
