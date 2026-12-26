//! Une période trop chargée pour une seule réponse de Metricool se lit par morceaux, sans trou.
use super::metricool::Scene;
use super::metricool_fiches::{billet, dans, il_y_a, instagram, ligne, JOUR};
use super::*;
use regie_formats::CodeErreur;

/// Les périodes demandées à cet outil, dans l'ordre.
fn periodes(scene: &Scene, outil: &str, [de, a]: [&str; 2]) -> Vec<(String, String)> {
    let entrees = scene.lu("entrees").replace('\\', "");
    let date = |entree: &str, nom: &str| entree.split_once(&format!("\"{nom}\":\"")).unwrap().1.split('"').next().unwrap().to_owned();
    entrees.lines().filter(|l| l.contains(&format!("\"{outil}\""))).map(|l| (date(l, de), date(l, a))).collect()
}

fn sans_trou(lues: &[(String, String)], entiere: &(String, String)) {
    assert_eq!((&lues.first().unwrap().0, &lues.last().unwrap().1), (&entiere.0, &entiere.1));
    assert!(lues.windows(2).all(|deux| deux[0].1 == deux[1].0), "{lues:?}");
}

#[test]
fn une_reponse_trop_longue_se_lit_en_plusieurs_fois() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    let (vieille, neuve) = (billet(1, &il_y_a(3 * JOUR), "Un", &[("instagram", "PUBLISHED", "https://www.instagram.com/reel/un/")]), billet(2, &dans(JOUR), "Deux", &[("instagram", "PENDING", "")]));
    scene.rendre("publications", json!({ "data": [vieille.clone()] }));
    // La première revient dans le morceau suivant : elle ne compte qu'une fois.
    scene.rendre("publications_suite", json!({ "data": [vieille, neuve] }));
    scene.poser("refus_publications", "3");
    instagram(&scene, &[ligne(&il_y_a(3 * JOUR), "https://www.instagram.com/reel/un/", "Un", "120")]);
    scene.poser("refus_instagram", "1");
    let vu = scene.lire().unwrap().metricool;
    assert_eq!(vu.a_relier.len(), 2, "{:?}", vu.a_relier);

    let billets = periodes(&scene, "getScheduledPosts", ["fromDate", "toDate"]);
    assert_eq!(billets.len(), 7);
    sans_trou(&billets[3..], &billets[0]);
    let chiffres = periodes(&scene, "getAnalyticsDataByMetrics", ["from", "to"]);
    sans_trou(&chiffres[1..3], &chiffres[0]);
    assert!(scene.lu("ordi/journal.jsonl").contains("getScheduledPosts : The result exceeds"));
}

#[test]
fn un_refus_qui_reste_arrete_la_lecture_sans_insister() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    scene.poser("refus_publications", "999");
    let panne = scene.lire().unwrap_err();
    assert_eq!(panne.code, CodeErreur::Occupe);
    assert!(scene.voir().lu_le.is_none());
    assert!(periodes(&scene, "getScheduledPosts", ["fromDate", "toDate"]).len() <= 12);
}
