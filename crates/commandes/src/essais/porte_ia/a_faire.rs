//! Une IA seule : ce qui l'attend, ce qu'elle demande sans s'arrêter, et la réponse qu'elle retrouve à son retour.
use super::*;
use regie_formats::{Evenement, Question, Reponse};

pub(super) fn liste(porte: &Porte) -> Value {
    porte.lire(json!({ "type": "a_faire" }))
}

pub(super) fn ligne<'a>(liste: &'a Value, quoi: &str) -> Option<&'a Value> {
    liste["a_faire"].as_array().unwrap().iter().find(|l| l["quoi"].as_str().unwrap().contains(quoi))
}

fn poser(texte: &str, video: Option<&Id>) -> Value {
    json!({ "type": "poser_question", "texte": texte, "video": video, "choix": ["La première", "La seconde"] })
}

fn questions(porte: &Porte) -> Vec<Question> {
    match porte.regie.agir(regie_formats::Action::Questions {}).unwrap() {
        Reponse::Questions(questions) => questions,
        autre => panic!("{autre:?}"),
    }
}

#[test]
fn chaque_chose_a_faire_dit_combien_lesquelles_et_quel_guide_ouvrir() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(3);
    let porte = Porte::ouverte(banc);
    let avant = liste(&porte);
    let a_trier = ligne(&avant, "à trier").unwrap();
    assert_eq!((&a_trier["combien"], &a_trier["guide"], a_trier["videos"].as_array().unwrap().len()), (&json!(3), &json!("ranger"), 3));
    assert!(a_trier["videos"][0]["titre"].is_string());

    porte.ok(json!({ "type": "classer", "videos": ids, "etape": { "type": "publiee" } }));
    let apres = liste(&porte);
    assert!(ligne(&apres, "à trier").is_none(), "ce qui est fait sort de la liste : {apres}");
}

#[test]
fn une_heure_passee_puis_des_chiffres_a_relever_se_suivent() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    porte.ok(json!({ "type": "planifier", "video": id, "reseaux": ["tiktok"], "le": "2026-01-05T17:00:00Z" }));
    let passee = liste(&porte);
    assert_eq!(ligne(&passee, "l'heure est passée").unwrap()["guide"], "sorties", "{passee}");

    porte.ok(json!({ "type": "constater", "video": id, "le": "2026-01-05T17:00:00Z", "liens": { "tiktok": "" } }));
    let sortie = liste(&porte);
    assert!(ligne(&sortie, "l'heure est passée").is_none(), "{sortie}");
    assert_eq!(ligne(&sortie, "Chiffres").unwrap()["guide"], "chiffres", "{sortie}");

    porte.ok(json!({ "type": "noter_chiffres", "video": id, "reseau": "tiktok", "releve": null, "le": "2026-01-07T17:00:00Z", "chiffres": { "vues": 12 } }));
    assert!(ligne(&liste(&porte), "Chiffres").is_none(), "une sortie de plus d'un mois ne se relève pas chaque semaine");
}

#[test]
fn une_question_attend_l_utilisateur_et_sa_reponse_revient_a_l_ia() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    let posee = porte.lire(poser("Quelle accroche ?", Some(&id)));
    let question = posee["question"].as_str().unwrap().to_owned();
    assert!(porte.annonces.lock().unwrap().iter().any(|e| matches!(e, Evenement::Questions)));
    assert_eq!(liste(&porte)["questions_en_attente"][0]["texte"], "Quelle accroche ?");

    assert!(porte.lire(poser("Quelle accroche ?", Some(&id)))["question"].is_null(), "la même question ne se pose pas deux fois");
    assert_eq!(questions(&porte).len(), 1);

    porte.ok(json!({ "type": "repondre_question", "question": question, "reponse": "La seconde" }));
    let lue = liste(&porte);
    assert_eq!(lue["reponses_de_l_utilisateur"][0]["reponse"], "La seconde");
    assert_eq!(lue["questions_en_attente"], json!([]));

    porte.lire(json!({ "type": "agir", "quoi": "Réponse lue", "actions": [{ "type": "retirer_questions", "questions": [question] }] }));
    assert!(questions(&porte).is_empty());
}

#[test]
fn personne_ne_repond_a_la_place_de_l_utilisateur() {
    let porte = Porte::ouverte(Banc::pret());
    let question = porte.lire(poser("On garde le début ?", None))["question"].clone();
    let lot = porte.lire(json!({ "type": "agir", "quoi": "Répondre", "actions": [{ "type": "repondre_question", "question": question, "reponse": "Oui" }] }));
    assert!(lot.to_string().contains("Seul l'utilisateur répond"), "{lot}");
    assert!(questions(&porte)[0].attend());
}

#[test]
fn une_question_vide_trop_longue_ou_sur_une_video_inconnue_ne_se_pose_pas() {
    let porte = Porte::ouverte(Banc::pret());
    let inconnue: Id = serde_json::from_value(json!("inconnue")).unwrap();
    porte.refus(poser(" ", None));
    porte.refus(poser(&"é".repeat(1_001), None));
    porte.refus(poser("Laquelle ?", Some(&inconnue)));
    porte.refus(json!({ "type": "poser_question", "texte": "Laquelle ?", "video": null, "choix": ["a", "a"] }));
}

#[test]
fn une_question_retiree_revient_quand_on_annule() {
    let porte = Porte::ouverte(Banc::pret());
    let question = porte.lire(poser("On garde le début ?", None))["question"].clone();
    porte.ok(json!({ "type": "retirer_questions", "questions": [question] }));
    assert!(questions(&porte).is_empty());
    porte.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(questions(&porte)[0].texte, "On garde le début ?");
}

/// Rangées par date, les sorties d'une vidéo ne se suivent pas toujours.
#[test]
fn une_video_sur_deux_reseaux_ne_compte_qu_une_fois() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    let porte = Porte::ouverte(banc);
    for (id, reseau, le) in [(&ids[0], "tiktok", "2026-01-05T10:00:00Z"), (&ids[1], "tiktok", "2026-01-05T12:00:00Z"), (&ids[0], "instagram", "2026-01-05T18:00:00Z")] {
        porte.ok(json!({ "type": "constater", "video": id, "le": le, "liens": { reseau: "" } }));
    }
    assert_eq!(ligne(&liste(&porte), "Chiffres").unwrap()["combien"], 2);
}

#[test]
fn une_automation_notee_il_y_a_longtemps_est_a_verifier() {
    let mut banc = Banc::pret();
    let noter = json!({ "type": "noter_automation", "automation": null, "contenu": { "nom": "Le guide", "outil": "ManyChat", "etat": "en_service", "declencheurs": [{ "genre": "commentaire", "mots": ["guide"] }] } });
    banc.ok(noter.clone());
    let fiche = fs::read_dir(banc.chemin("Regie/Données de Régie/automations")).unwrap().next().unwrap().unwrap().path();
    let mut lue: Value = serde_json::from_slice(&fs::read(&fiche).unwrap()).unwrap();
    (lue["notee_le"], lue["modifiee_le"]) = (json!("2026-01-05T17:00:00Z"), json!("2026-01-05T17:00:00Z"));
    fs::write(&fiche, lue.to_string()).unwrap();
    banc.relancer();
    let porte = Porte::ouverte(banc);
    let avant = liste(&porte);
    let vieille = ligne(&avant, "Automations").unwrap();
    assert_eq!((&vieille["combien"], &vieille["guide"]), (&json!(1), &json!("automations")));
    // La noter telle quelle suffit : elle vient d'être vérifiée.
    porte.ok(noter);
    assert!(ligne(&liste(&porte), "Automations").is_none());
}
