//! Ce qu'une entrée d'historique écrite par quelqu'un d'autre ne peut pas faire, et ce qu'une IA peut demander.
use super::*;
use crate::auteur::au_nom_de_l_ia;
use crate::essais::historique::actions;
use regie_formats::bornes::{CHEMIN_CARACTERES, IMAGES_DESSUS_MAX, MEDIAS_MAX, MONTAGE_OCTETS, PLANS_MAX, POINTS_VOLUME_MAX, SONS_MONTAGE_MAX, SOUS_TITRES_MAX, TEXTES_MAX, TEXTE_MONTAGE_CARACTERES};
use regie_formats::{Animation, CodeErreur, ContenuDessus, Dessus, MotDit, Phrase, PhrasesMedia, PointVolume, Volume};

#[test]
fn une_entree_forgee_ne_pose_rien_de_faux() {
    for forger in [(|m| m["video"] = json!("autre")) as fn(&mut Value), |m| m["version"] = json!(9), |m| m["plans"][0]["duree_s"] = json!(-1.0), |m| m["plans"][0]["media"] = json!("absent")] {
        let scene = Scene::montee();
        scene.changer("retirer", json!([{ "quoi": "retirer_plan", "id": "a" }])).unwrap();
        let derniere = actions(&scene.banc, Some(&scene.id)).remove(0).id;
        let chemin = scene.banc.chemin(&format!("Regie/Données de Régie/historique/{}/{derniere}.json", scene.id));
        let mut entree: Value = serde_json::from_slice(&fs::read(&chemin).unwrap()).unwrap();
        forger(&mut entree["defaire"][0]["avant"]);
        fs::write(&chemin, serde_json::to_vec(&entree).unwrap()).unwrap();
        assert!(!actions(&scene.banc, Some(&scene.id))[0].annulable);
        scene.refuse(json!({ "type": "annuler", "action": derniere }), CodeErreur::ChangeAilleurs, "Quelque chose a changé ailleurs entre-temps. Regarde la version actuelle, puis recommence.");
    }
}

/// Changé depuis un autre ordinateur : l'action d'ici ne s'annule plus par-dessus.
#[test]
fn un_montage_change_ailleurs_ne_se_recouvre_pas() {
    let scene = Scene::montee();
    let mut montage = scene.montage();
    montage.plans.remove(1);
    montage.revision += 1;
    fs::write(scene.fichier(), serde_json::to_vec(&montage).unwrap()).unwrap();
    assert!(!actions(&scene.banc, Some(&scene.id))[0].annulable);
    assert_eq!(code(scene.banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(scene.montage(), montage);
}

/// Écrit plus lourd qu'il ne se relit, il serait perdu à la prochaine ouverture.
#[test]
fn un_montage_plein_se_relit_et_un_trop_lourd_ne_s_ecrit_pas() {
    let scene = Scene::montee();
    let id = |lettre: &str, rang: usize| Id::try_from(format!("{lettre}{rang:0>39}")).unwrap();
    let remplir = |montage: &mut Montage, mots: usize| {
        let volume = Volume::Points((0..POINTS_VOLUME_MAX).map(|i| PointVolume { t: 0.123 + i as f64, db: -12.345 }).collect());
        let (film, plan, son) = (montage.media(&montage.plans[0].media).unwrap().clone(), montage.plans[0].clone(), montage.pistes[0].parties[0].clone());
        montage.medias.extend((montage.medias.len()..MEDIAS_MAX).map(|i| MediaMontage { id: id("m", i), nom: "a".repeat(CHEMIN_CARACTERES), ..film.clone() }));
        montage.plans = (0..PLANS_MAX).map(|i| regie_formats::Plan { id: id("p", i), volume: volume.clone(), ..plan.clone() }).collect();
        let dessus = |rang: usize, contenu: ContenuDessus| Dessus { id: id("d", rang), debut_s: 0.123, duree_s: 2.345, x: 0.123, y: -0.123, rotation: 12.345, opacite: 0.987, arrivee: Animation::Glisser, depart: Animation::Glisser, contenu };
        montage.dessus = (0..TEXTES_MAX).map(|i| dessus(i, ContenuDessus::Texte { texte: "a".repeat(TEXTE_MONTAGE_CARACTERES), style: Box::new(montage.sous_titres.style.texte.clone()) })).collect();
        montage.dessus.extend((0..IMAGES_DESSUS_MAX).map(|i| dessus(TEXTES_MAX + i, ContenuDessus::Media { media: film.id.clone(), depart_s: 1.234, largeur: 0.567 })));
        let mot = MotDit { debut_s: 1234.567, fin_s: 1234.678, texte: "jardin".into() };
        let phrases = (0..SOUS_TITRES_MAX).map(|i| Phrase { id: id("t", i), debut_s: 1234.567, fin_s: 1235.678, mots: vec![mot.clone(); mots], corrigee: false }).collect();
        montage.sous_titres.medias = vec![PhrasesMedia { media: film.id.clone(), phrases }];
        montage.pistes[0].parties = (0..SONS_MONTAGE_MAX).map(|i| regie_formats::Partie { id: id("s", i), volume: volume.clone(), ..son.clone() }).collect();
    };
    let avant = scene.banc.photo("Regie");
    let refus = scene.poser_sans_page(|montage| remplir(montage, 40)).unwrap_err();
    assert_eq!((refus.code, scene.banc.photo("Regie")), (CodeErreur::Plein, avant));
    // Quatre mots par sous-titre : vingt mille, deux heures de paroles.
    scene.poser_sans_page(|montage| remplir(montage, 4)).unwrap();
    assert!(scene.octets().len() as u64 > MONTAGE_OCTETS / 4);
    assert_eq!((scene.montage().plans.len(), scene.montage().medias.len()), (PLANS_MAX, MEDIAS_MAX));
}

/// Ses ajouts, même nombreux, ne poussent pas hors de l'historique ce qu'elle a retiré.
#[test]
fn ce_qu_une_ia_retire_d_un_montage_a_sa_place_a_part() {
    let scene = Scene::montee();
    let _ia = au_nom_de_l_ia(None);
    for (geste, changement, retire) in [("ajouter", poser_plan("c", 0.0, 2.0), false), ("retirer", json!({ "quoi": "retirer_plan", "id": "c" }), true)] {
        let action = scene.changer(geste, json!([changement])).unwrap().action.unwrap();
        let entree: Value = serde_json::from_slice(&fs::read(scene.banc.chemin(&format!("Regie/Données de Régie/historique/{}/{action}.json", scene.id))).unwrap()).unwrap();
        assert_eq!((entree["par"].as_str(), entree["retire"].as_bool().unwrap_or(false)), (Some("ia"), retire), "{geste}");
    }
}
