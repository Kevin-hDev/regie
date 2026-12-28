//! Un lot : les actions de l'appli par dizaines, une seule ligne d'historique, un seul geste pour tout défaire.
use super::ecritures::{idee, pret};
use super::*;
use regie_formats::bornes::{HISTORIQUES_VIDEOS, IA_ACTIONS_LOT};
use regie_formats::{Auteur, EtatRetour, MotifSauvegarde, Reseau};

pub(super) fn agir(quoi: &str, actions: Vec<Value>) -> Value {
    json!({ "type": "agir", "quoi": quoi, "actions": actions })
}

fn legende(video: &Id, texte: &str) -> Value {
    json!({ "type": "ecrire_legende", "video": video, "reseau": "tiktok", "texte": texte })
}

fn nombreuses(combien: usize) -> (Porte, Vec<Id>) {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(combien);
    (Porte::ouverte(banc), ids)
}

fn legendes(porte: &Porte, ids: &[Id]) -> Vec<Option<String>> {
    ids.iter().map(|id| porte.fiche(id).legendes.get(&Reseau::Tiktok).cloned()).collect()
}

/// L'historique ne garde que les douze dernières vidéos touchées : un lot n'y prend qu'une place.
#[test]
fn soixante_legendes_s_annulent_et_se_retablissent_d_un_geste() {
    let (porte, ids) = nombreuses(60);
    assert!(ids.len() > 4 * HISTORIQUES_VIDEOS);
    let siennes = || porte.historique().into_iter().filter(|a| a.par == Auteur::Utilisateur).map(|a| a.id).collect::<Vec<_>>();
    let avant = siennes();
    let rendu = porte.lire(agir("Légendes de la semaine", ids.iter().map(|id| legende(id, "Enfin")).collect()));
    assert_eq!((&rendu["faites"], &rendu["refusees"]), (&json!(60), &json!(0)));
    let ligne = porte.historique().remove(0);
    assert_eq!((ligne.quoi.as_str(), ligne.par, ligne.annulable, ligne.annulee), ("Légendes de la semaine (60 actions)", Auteur::Ia, true, false));
    assert_eq!(json!(ligne.id), rendu["lot"]);
    let annonces = porte.annonces.lock().unwrap().iter().filter(|a| matches!(a, Evenement::ParIa { .. })).count();
    assert_eq!(annonces, 1);

    porte.ok(json!({ "type": "annuler", "action": ligne.id }));
    assert!(legendes(&porte, &ids).iter().all(Option::is_none));
    assert!(porte.historique()[0].annulee);
    porte.ok(json!({ "type": "retablir", "action": null }));
    assert!(legendes(&porte, &ids).iter().all(|l| l.as_deref() == Some("Enfin")));
    porte.ok(json!({ "type": "annuler", "action": null }));
    assert!(legendes(&porte, &ids).iter().all(Option::is_none));
    assert_eq!(siennes(), avant);
}

/// Les mêmes fiches changées plusieurs fois : le lot se défait à l'envers, et se refait à l'endroit.
#[test]
fn un_lot_qui_revient_sur_ses_pas_se_defait_dans_l_ordre() {
    let (porte, ids) = nombreuses(2);
    porte.ok(legende(&ids[0], "la sienne"));
    let renommer = |titre: &str| json!({ "type": "renommer", "video": ids[0], "titre": titre });
    let titre = porte.fiche(&ids[0]).titre;
    porte.lire(agir("Ranger", vec![renommer("Un"), legende(&ids[0], "a"), renommer("Deux"), legende(&ids[1], "b"), renommer("Trois")]));
    let vu = || (porte.fiche(&ids[0]).titre, legendes(&porte, &ids));
    let apres = vu();
    assert_eq!(apres, ("Trois".into(), vec![Some("a".into()), Some("b".into())]));
    porte.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(vu(), (titre, vec![Some("la sienne".into()), None]));
    porte.ok(json!({ "type": "retablir", "action": null }));
    assert_eq!(vu(), apres);
}

#[test]
fn une_action_refusee_n_arrete_pas_les_suivantes() {
    let (porte, id, retour) = pret();
    let clore = json!({ "type": "modifier_retour", "video": id, "retour": retour, "texte": null, "etat": "clos", "reponse": null });
    let rendu = porte.lire(agir("Tout finir", vec![
        json!({ "type": "voler" }),
        json!({ "type": "renommer", "video": id }),
        legende(&Id::try_from("absente".to_owned()).unwrap(), "a"),
        json!({ "type": "ouvrir_porte_ia", "ouverte": false }),
        clore,
        json!({ "type": "video", "video": id }),
    ]));
    assert_eq!((&rendu["faites"], &rendu["refusees"]), (&json!(2), &json!(4)));
    let refus = |rang: usize| rendu["actions"][rang]["refus"].as_str().unwrap().to_owned();
    assert!(refus(0).contains("ecrire_legende"), "{}", refus(0));
    assert!(refus(1).contains("titre"), "{}", refus(1));
    assert!(refus(3).contains("Seul l'utilisateur"), "{}", refus(3));
    assert_eq!(rendu["actions"][5]["donnees"]["vue"]["id"], json!(id));
    assert_eq!(porte.fiche(&id).retours[0].etat, EtatRetour::Clos);
    assert!(porte.vue().ouverte);
}

#[test]
fn ce_qui_a_change_depuis_reste_et_le_dit() {
    let (porte, ids) = nombreuses(3);
    let lot = porte.lire(agir("Légendes", ids.iter().map(|id| legende(id, "Enfin")).collect()))["lot"].clone();
    porte.ok(legende(&ids[1], "retouchée"));
    let Reponse::Annuler(ligne) = porte.ok(json!({ "type": "annuler", "action": lot })) else { unreachable!() };
    assert!(ligne.quoi.contains("(2 sur 3, le reste a changé depuis)"), "{}", ligne.quoi);
    assert_eq!(legendes(&porte, &ids), [None, Some("retouchée".into()), None]);
}

/// Deux lots de suite sur la même légende : défaire le second ne touche pas au premier.
#[test]
fn deux_automations_du_meme_nom_ne_se_remplacent_pas_dans_un_lot() {
    let (porte, _) = nombreuses(1);
    let note = |nom: &str| json!({ "type": "noter_automation", "automation": null, "contenu": crate::essais::automations::contenu(nom) });
    let rendu = porte.lire(agir("Tes automations", vec![note("Mot, puis lien"), note(" mot, puis LIEN"), note("Autre")]));
    assert_eq!((&rendu["faites"], &rendu["refusees"]), (&json!(2), &json!(1)));
    assert!(rendu["actions"][1]["refus"].as_str().unwrap().contains("porte déjà ce nom"));
}

#[test]
fn deux_lots_ne_se_melangent_pas() {
    let (porte, ids) = nombreuses(1);
    porte.lire(agir("Un", vec![legende(&ids[0], "a")]));
    porte.lire(agir("Deux", vec![legende(&ids[0], "b")]));
    porte.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(legendes(&porte, &ids), [Some("a".into())]);
}

#[test]
fn une_ia_ajoute_un_dossier_qu_elle_designe_elle_meme() {
    let (porte, _, _) = pret();
    let lieu = porte.chemin("ailleurs");
    fs::create_dir_all(lieu.join("Le lac")).unwrap();
    fs::write(lieu.join("Le lac/film.mp4"), "film").unwrap();
    let rendu = porte.lire(agir("Ajouter mes vidéos", vec![
        json!({ "type": "ajouter_source", "lieu": lieu, "nom": "Ailleurs", "decoupe": "dossier", "ignores": [] }),
        json!({ "type": "examiner_source", "lieu": "pas/un/chemin", "decoupe": null }),
    ]));
    assert_eq!((&rendu["faites"], &rendu["refusees"]), (&json!(1), &json!(1)), "{rendu}");
    let vues = porte.lire(json!({ "type": "lire_videos" }));
    let trouvee = vues["videos"].as_array().unwrap().iter().any(|v| v["source"] == "Ailleurs" && v["dossier"] == "Le lac");
    assert!(trouvee, "{vues}");
}

#[test]
fn un_lot_a_un_nom_et_cent_actions_au_plus() {
    let (porte, _, _) = pret();
    let une = || idee("a");
    assert!(porte.refus(agir(" ", vec![une()])).contains("quoi"));
    assert!(porte.refus(agir("a\nb", vec![une()])).contains("quoi"));
    assert!(porte.refus(agir("Rien", vec![])).contains("1 à 100"));
    assert!(porte.refus(agir("Trop", vec![une(); IA_ACTIONS_LOT + 1])).contains("1 à 100"));
}

/// Douze vidéos retouchées depuis prennent toutes les places : les autres du lot gardent quand même leur historique.
#[test]
fn un_lot_s_annule_encore_apres_douze_retouches() {
    let (porte, ids) = nombreuses(3 * HISTORIQUES_VIDEOS);
    let rendu = porte.lire(agir("Légendes", ids.iter().map(|id| legende(id, "Enfin")).collect()));
    for id in &ids[..HISTORIQUES_VIDEOS] {
        porte.lire(agir("Retouche", vec![legende(id, "Retouchée")]));
    }
    let Reponse::Annuler(ligne) = porte.ok(json!({ "type": "annuler", "action": rendu["lot"] })) else { unreachable!() };
    assert!(ligne.quoi.contains("(24 sur 36, le reste a changé depuis)"), "{}", ligne.quoi);
    let restent = legendes(&porte, &ids);
    assert!(restent[..HISTORIQUES_VIDEOS].iter().all(|l| l.as_deref() == Some("Retouchée")));
    assert_eq!(restent[HISTORIQUES_VIDEOS..], vec![None; 2 * HISTORIQUES_VIDEOS]);
}

#[test]
fn un_disque_qui_lache_ne_se_dit_pas_changement() {
    let mut dites = Vec::new();
    for pas in 1..40 {
        let (porte, ids) = nombreuses(3);
        let rendu = porte.lire(agir("Légendes", ids.iter().map(|id| legende(id, "Enfin")).collect()));
        crate::ecriture::coupure::apres(Some(pas));
        let retour = porte.agir(json!({ "type": "annuler", "action": rendu["lot"] }));
        crate::ecriture::coupure::apres(None);
        if let Ok(Reponse::Annuler(ligne)) = retour {
            dites.push(ligne.quoi);
        }
        if dites.len() == 3 {
            break;
        }
    }
    assert!(dites.iter().any(|d| d.contains("la suite a échoué, recommence")), "{dites:?}");
    assert!(!dites.iter().any(|d| d.contains("a changé depuis")), "{dites:?}");
}

#[test]
fn sans_dossier_ce_qui_est_fait_se_dit_quand_meme() {
    let porte = Porte::ouverte(Banc::nu());
    let rendu = porte.lire(agir("Regarder", vec![json!({ "type": "demarrage" })]));
    assert_eq!((&rendu["faites"], &rendu["refusees"]), (&json!(1), &json!(0)));
}

#[test]
fn fermer_la_porte_arrete_le_lot_en_route() {
    let (porte, ids) = nombreuses(40);
    porte.regie.ecouter(Box::new(|evenement| if matches!(evenement, Evenement::Videos { .. }) { std::thread::sleep(Duration::from_millis(50)) }));
    let adresse = porte.adresse();
    let lot = agir("Légendes", ids.iter().map(|id| legende(id, "Enfin")).collect());
    let ecrites = || legendes(&porte, &ids).iter().filter(|l| l.is_some()).count();
    std::thread::scope(|fils| {
        let demande = fils.spawn(|| demander_a(&adresse, &lot));
        while ecrites() < 3 {
            std::thread::sleep(Duration::from_millis(5));
        }
        porte.basculer(false);
        let a_la_fermeture = ecrites();
        let _coupee = demande.join();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(ecrites(), a_la_fermeture);
        assert!(a_la_fermeture < ids.len());
    });
}

/// Elle en fait une avant un grand changement, et y revient, sauf si l'utilisateur a décoché la case.
#[test]
fn une_ia_sauvegarde_et_revient_si_l_utilisateur_le_permet() {
    let (porte, ids) = nombreuses(1);
    let faite = porte.lire(agir("Sauvegarder", vec![json!({ "type": "sauvegarder" })]));
    let nom = faite["actions"][0]["donnees"]["sauvegardes"][0]["nom"].clone();
    porte.ok(legende(&ids[0], "Enfin"));
    let revenir = agir("Revenir", vec![json!({ "type": "revenir_a_sauvegarde", "nom": nom })]);
    let refuser = |droits: Value| porte.ok(json!({ "type": "changer_preference", "preference": { "nom": "refus_ia", "valeur": droits } }));
    refuser(json!(["sauvegardes"]));
    let lot = porte.lire(revenir.clone());
    assert!(lot.to_string().contains("revenir à une sauvegarde"), "{lot}");
    assert_eq!(legendes(&porte, &ids), [Some("Enfin".into())]);
    let annonces = || porte.annonces.lock().unwrap().iter().filter(|a| matches!(a, Evenement::RetourParIa)).count();
    assert_eq!(annonces(), 0);
    refuser(json!([]));
    porte.lire(revenir);
    assert_eq!((legendes(&porte, &ids), annonces()), (vec![None], 1));
    // L'annonce passe, et Régie a pu tourner sans fenêtre : l'Accueil le dit jusqu'à ce que l'utilisateur, lui, ouvre la liste.
    porte.lire(agir("Relire", vec![json!({ "type": "sauvegardes" })]));
    let dit = || {
        let Reponse::Demarrage(demarrage) = porte.ok(json!({ "type": "demarrage" })) else { unreachable!() };
        demarrage.retour_ia
    };
    let avant = dit();
    let Reponse::Sauvegardes(vues) = porte.ok(json!({ "type": "sauvegardes" })) else { unreachable!() };
    let gardee = vues.sauvegardes.into_iter().find(|s| s.motif == MotifSauvegarde::RetourIa).unwrap();
    assert_eq!((avant, dit()), (Some(gardee.faite_le), None));
}

/// L'envoi se ferme au bout de dix minutes : l'utilisateur doit le savoir ouvert, et seulement quand il l'est.
#[test]
fn un_envoi_prepare_par_une_ia_s_annonce_et_un_envoi_refuse_non() {
    let porte = Porte::ouverte(Banc::avec_deux_films());
    let annonces = || porte.annonces.lock().unwrap().iter().filter(|a| matches!(a, Evenement::EnvoiParIa)).count();
    let envoi = |chemin: &str| json!({ "type": "ouvrir_envoi", "fichiers": [{ "type": "source", "source": "s", "chemin": chemin }], "legende_de": null });
    let absent = porte.lire(agir("Envoyer un film absent", vec![envoi("absent.mp4")]));
    assert!(absent["actions"][0]["refus"].is_string(), "{absent}");
    assert_eq!(annonces(), 0);
    porte.lire(agir("Envoyer un film", vec![envoi("lac.mp4")]));
    assert_eq!(annonces(), 1);
    porte.ok(json!({ "type": "fermer_envoi" }));
}
