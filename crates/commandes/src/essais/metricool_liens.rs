//! À quelle vidéo va une publication : ce qui la relie, ce qui la délie, et ce qui reste à demander.
use super::historique::{basculer, nu};
use super::metricool_fiches::{billet, dans, il_y_a, instagram, ligne, Table, DEUX, HEURE, JOUR, LEGENDE};
use super::metricool::Scene;
use super::*;
use regie_formats::{CodeErreur, Reseau};

const SUR_TIKTOK: &str = "https://www.tiktok.com/@compte/video/";

fn en_ligne(numero: u64) -> String {
    format!("{SUR_TIKTOK}{numero}")
}

#[test]
fn dans_le_doute_regie_demande() {
    let table = Table::neuve(2);
    let (un, deux) = (il_y_a(9 * JOUR), dans(30 * HEURE));
    let billets = [billet(1, &un, LEGENDE, &[("tiktok", "PUBLISHED", "https://www.tiktok.com/@compte/video/1")]), billet(2, &deux, LEGENDE, &[("tiktok", "PENDING", "")])];
    let lu = table.lire(&billets);
    // Le même texte deux fois sur le même réseau : elle propose, et n'écrit rien.
    assert_eq!((lu.action, lu.videos), (None, 0));
    let propose: Vec<_> = lu.metricool.a_relier.iter().map(|p| (p.publication.as_str(), p.video.as_ref())).collect();
    assert_eq!(propose, [("2", Some(&table.videos[0])), ("1", Some(&table.videos[0]))]);
    let lu = table.relier(json!({ "1": table.videos[0], "2": table.videos[1] })).unwrap();
    assert_eq!((lu.videos, lu.metricool.a_relier.len()), (2, 0));
    assert_eq!(table.prevue(1, Reseau::Tiktok), Some(deux));
    // Une vidéo n'a qu'une place par réseau.
    let encore = billet(3, &un, "Autre chose", &[("tiktok", "PUBLISHED", "https://www.tiktok.com/@compte/video/3")]);
    table.lire(&[billets[0].clone(), billets[1].clone(), encore]);
    let refus = table.relier(json!({ "3": table.videos[0] })).unwrap_err();
    assert!(refus.code == CodeErreur::DemandeInvalide && refus.message.contains("une autre publication"), "{}", refus.message);
    assert_eq!(table.relier(json!({ "99": null })).unwrap_err().code, CodeErreur::Introuvable);
    assert_eq!(table.relier(json!({})).unwrap_err().code, CodeErreur::DemandeInvalide);
}

#[test]
fn reliee_par_erreur_elle_change_de_video() {
    let table = Table::neuve(2);
    let le = il_y_a(2 * JOUR);
    instagram(&table.scene, &[ligne(&le, "https://www.instagram.com/reel/AbC/", LEGENDE, "10")]);
    table.lire(&[billet(1, &le, LEGENDE, &[("instagram", "PUBLISHED", "https://www.instagram.com/reel/AbC/")])]);
    table.relier(json!({ "1": table.videos[1] })).unwrap();
    assert_eq!(table.sortie(0, Reseau::Instagram), None);
    assert_eq!(table.sortie(1, Reseau::Instagram).unwrap().releves.len(), 1);
}

#[test]
fn annuler_une_lecture_ne_la_laisse_pas_recommencer_toute_seule() {
    let table = Table::neuve(1);
    let avant = nu(&table.scene.banc, &table.videos[0]);
    let billets = [billet(1, &dans(30 * HEURE), LEGENDE, &DEUX)];
    assert!(table.lire(&billets).action.is_some());
    basculer(&table.scene.banc, "annuler");
    assert_eq!(nu(&table.scene.banc, &table.videos[0]), avant);
    let vu = table.lire(&billets).metricool;
    assert_eq!((nu(&table.scene.banc, &table.videos[0]), vu.a_relier.len()), (avant, 1));
    assert_eq!(vu.a_relier[0].video.as_ref(), Some(&table.videos[0]));
}

#[test]
fn annuler_rend_la_question_meme_a_une_video_deja_datee() {
    let table = Table::neuve(1);
    let (sienne, autre) = (dans(50 * HEURE), dans(30 * HEURE));
    table.scene.banc.ok(json!({ "type": "planifier", "video": table.videos[0], "reseaux": ["tiktok"], "le": sienne }));
    let billets = |le: &str| [billet(1, le, LEGENDE, &DEUX[..1])];
    table.lire(&billets(&autre));
    assert_eq!((table.prevue(0, Reseau::Tiktok), table.scene.voir().a_relier.len()), (Some(autre.clone()), 0));
    basculer(&table.scene.banc, "annuler");
    assert_eq!(table.lire(&billets(&autre)).metricool.a_relier.len(), 1);
    assert_eq!(table.prevue(0, Reseau::Tiktok), Some(sienne.clone()));
    basculer(&table.scene.banc, "retablir");
    assert_eq!((table.prevue(0, Reseau::Tiktok), table.scene.voir().a_relier.len()), (Some(autre), 0));
    // Déplacée chez Metricool à la date qu'elle avait d'abord ici : elle reste reliée.
    assert_eq!(table.lire(&billets(&sienne)).metricool.a_relier.len(), 0);
    assert_eq!(table.prevue(0, Reseau::Tiktok), Some(sienne));
}

#[test]
fn se_reconnecter_garde_la_date_corrigee_dans_regie() {
    let table = Table::neuve(1);
    let (le, corrigee) = (dans(30 * HEURE), dans(50 * HEURE));
    let billets = [billet(1, &le, LEGENDE, &DEUX)];
    table.lire(&billets);
    table.scene.banc.ok(json!({ "type": "planifier", "video": table.videos[0], "reseaux": ["tiktok"], "le": corrigee }));
    table.scene.connecter().unwrap();
    assert_eq!(table.lire(&billets).action, None);
    assert_eq!((table.prevue(0, Reseau::Tiktok), table.prevue(0, Reseau::Instagram)), (Some(corrigee), Some(le)));
}

#[test]
fn taire_un_echec_ne_retire_pas_la_sortie_reussie_ailleurs() {
    let table = Table::neuve(1);
    let (le, lien) = (il_y_a(2 * JOUR), "https://www.instagram.com/reel/AbC/");
    let billets = [billet(1, &le, LEGENDE, &[("instagram", "PUBLISHED", lien), ("tiktok", "ERROR", "")])];
    assert_eq!(table.lire(&billets).metricool.pas_parties.len(), 1);
    let vu = table.relier(json!({ "1": null })).unwrap().metricool;
    assert_eq!((vu.pas_parties.len(), vu.a_relier.len(), vu.ecartees), (0, 0, 1));
    // Toujours reliée : ses chiffres arrivent encore.
    instagram(&table.scene, &[ligne(&le, lien, LEGENDE, "10")]);
    table.lire(&billets);
    let sortie = table.sortie(0, Reseau::Instagram).unwrap();
    assert_eq!((sortie.lien.as_str(), sortie.releves.len()), (lien, 1));
    table.scene.banc.ok(json!({ "type": "revoir_publications" }));
    assert_eq!(table.scene.voir().pas_parties.len(), 1);
}

#[test]
fn une_publication_ratee_laisse_sa_place_a_la_suivante() {
    let table = Table::neuve(1);
    let (le, encore) = (il_y_a(2 * JOUR), dans(30 * HEURE));
    let ratee = billet(1, &le, LEGENDE, &[("instagram", "PUBLISHED", "https://www.instagram.com/reel/AbC/"), ("tiktok", "ERROR", "")]);
    table.lire(std::slice::from_ref(&ratee));
    let lu = table.lire(&[ratee, billet(2, &encore, LEGENDE, &DEUX[..1])]);
    assert_eq!((table.prevue(0, Reseau::Tiktok), lu.metricool.a_relier.len()), (Some(encore), 0));
}

#[test]
fn deux_publications_pour_une_place_ne_bloquent_pas_la_lecture() {
    let table = Table::neuve(1);
    let (le, lien) = (il_y_a(2 * JOUR), "https://www.instagram.com/reel/ZZ9/");
    table.scene.banc.ok(json!({ "type": "constater", "video": table.videos[0], "le": le, "liens": { "instagram": lien } }));
    let lu = table.lire(&[billet(1, &le, LEGENDE, &[("tiktok", "PUBLISHED", &en_ligne(2))]), billet(2, &le, "Un tout autre texte", &[("instagram", "PUBLISHED", lien), ("tiktok", "PUBLISHED", &en_ligne(1))])]);
    // Le lien l'emporte sur le texte ; l'autre publication attend sa réponse.
    assert_eq!(table.sortie(0, Reseau::Tiktok).unwrap().lien, en_ligne(1));
    assert_eq!(lu.metricool.a_relier.iter().map(|p| p.publication.as_str()).collect::<Vec<_>>(), ["1"]);
}

#[test]
fn une_video_deja_sortie_ne_prend_pas_une_autre_publication() {
    let table = Table::neuve(2);
    let le = il_y_a(9 * JOUR);
    table.scene.banc.ok(json!({ "type": "constater", "video": table.videos[0], "le": le, "liens": { "tiktok": "" } }));
    let suivante = dans(30 * HEURE);
    let lu = table.lire(&[billet(1, &suivante, LEGENDE, &DEUX[..1]), billet(2, &suivante, "Autre chose", &DEUX[..1])]);
    assert_eq!((lu.action, lu.metricool.a_relier.iter().map(|p| &p.video).collect::<Vec<_>>()), (None, vec![&None, &None]));
    for choix in [json!({ "1": table.videos[0] }), json!({ "1": table.videos[1], "2": table.videos[1] })] {
        let refus = table.relier(choix).unwrap_err();
        assert!(refus.code == CodeErreur::DemandeInvalide && refus.message.contains("une autre publication"), "{}", refus.message);
    }
    assert_eq!((table.prevue(0, Reseau::Tiktok), table.sortie(1, Reseau::Tiktok)), (None, None));
    assert_eq!(table.scene.voir().a_relier.len(), 2);
}

#[test]
fn elle_n_est_en_ligne_qu_une_fois_partie_partout() {
    let table = Table::neuve(1);
    let (le, demain) = (il_y_a(2 * JOUR), dans(30 * HEURE));
    let tiktok = billet(1, &le, LEGENDE, &[("tiktok", "PUBLISHED", &en_ligne(1))]);
    table.lire(&[tiktok.clone(), billet(2, &demain, LEGENDE, &DEUX[1..])]);
    assert_eq!(table.prevue(0, Reseau::Instagram), Some(demain));
    assert_ne!(table.scene.banc.fiche(&table.videos[0]).etape, Etape::Publiee);
    table.lire(&[tiktok, billet(2, &il_y_a(HEURE), LEGENDE, &[("instagram", "PUBLISHED", "https://www.instagram.com/reel/AbC/")])]);
    assert_eq!(table.scene.banc.fiche(&table.videos[0]).etape, Etape::Publiee);
}

/// La vidéo a changé de dossier depuis la dernière relecture, et sa légende a reçu une phrase au moment de la programmer.
#[test]
fn une_video_rangee_ailleurs_se_reconnait() {
    const LONGUE: &str = "Trois astuces pour ranger ton bureau en dix minutes, même le lundi matin.\n\n#rangement #bureau";
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    let banc = &scene.banc;
    banc.poser("mes vidéos/lac/film.mp4", "lac", 0);
    banc.poser("mes vidéos/lac/legende.txt", LONGUE, 0);
    assert_eq!(banc.ajouter("mes vidéos", "dossier").ajoutees, 1);
    let lac = banc.videos().into_iter().find(|v| v.titre == "lac").unwrap().id;
    fs::create_dir_all(banc.chemin("mes vidéos/programmées")).unwrap();
    fs::rename(banc.chemin("mes vidéos/lac"), banc.chemin("mes vidéos/programmées/lac")).unwrap();
    let le = dans(30 * HEURE);
    let publiee = LONGUE.replace("\n\n", "\n\nDis-moi en commentaire laquelle tu essaies.\n\n");
    scene.rendre("publications", json!({ "data": [billet(1, &le, &publiee, &[("tiktok", "PENDING", "")])] }));
    let lu = scene.lire().unwrap();
    assert_eq!((lu.videos, lu.metricool.a_relier.len()), (1, 0));
    assert_eq!(banc.fiche(&lac).sorties[&Reseau::Tiktok].prevue_le, Some(le));
}

#[test]
fn une_publication_sans_lien_ne_prend_pas_la_place_de_la_vraie() {
    let table = Table::neuve(1);
    let (hier, le) = (il_y_a(30 * HEURE), il_y_a(3 * HEURE));
    let fantome = billet(1, &hier, LEGENDE, &[("tiktok", "PUBLISHED", "")]);
    let seul = table.lire(std::slice::from_ref(&fantome));
    assert_eq!((seul.videos, seul.metricool.a_relier[0].video.clone()), (0, None));
    let lu = table.lire(&[fantome, billet(2, &le, LEGENDE, &[("tiktok", "PUBLISHED", &en_ligne(2))])]);
    assert_eq!((lu.videos, lu.metricool.a_relier.len(), lu.metricool.a_relier[0].video.clone()), (1, 1, None));
    assert_eq!(table.sortie(0, Reseau::Tiktok).unwrap().lien, en_ligne(2));
}
