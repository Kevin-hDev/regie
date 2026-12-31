//! Les cases de l'utilisateur : ce qu'il a décoché, une IA ne le fait par aucun chemin, et elle ne peut pas le recocher.
use super::ecritures::idee;
use super::lots::agir;
use super::*;
use regie_formats::DroitIa;
use std::sync::atomic::{AtomicU32, Ordering};

impl Porte {
    pub(super) fn refuser(&self, droits: &[DroitIa]) {
        self.ok(json!({ "type": "changer_preference", "preference": { "nom": "refus_ia", "valeur": droits } }));
    }

    /// Ce que rend une seule action d'IA : ses données, ou la phrase du refus.
    pub(super) fn une(&self, action: Value) -> Result<Value, String> {
        let lot = self.lire(agir("Essai", vec![action]));
        let faite = &lot["actions"][0];
        faite["refus"].as_str().map_or_else(|| Ok(faite["donnees"].clone()), |refus| Err(refus.into()))
    }
}

fn jeter() -> Value {
    json!({ "type": "jeter", "fichiers": [{ "type": "source", "source": "absente", "chemin": "absent.mp4" }] })
}

/// Une action par droit, toutes bien formées : seul le droit peut les arrêter.
fn une_par_droit(video: &Id) -> Vec<(DroitIa, Value)> {
    vec![
        (DroitIa::Videos, json!({ "type": "renommer", "video": video, "titre": "Autre" })),
        (DroitIa::Textes, json!({ "type": "ecrire_legende", "video": video, "reseau": "tiktok", "texte": "Enfin" })),
        (DroitIa::Fabriquer, json!({ "type": "ajouter_reclamation", "element": video, "texte": "Bloquée", "video": null, "reseau": null })),
        (DroitIa::Sorties, json!({ "type": "revoir_publications" })),
        (DroitIa::Retirer, json!({ "type": "retirer_videos", "videos": [video] })),
        (DroitIa::Jeter, jeter()),
        (DroitIa::Vider, json!({ "type": "vider_reste", "reste": "versions" })),
        (DroitIa::Sauvegardes, json!({ "type": "changer_preference", "preference": { "nom": "sauvegardes_gardees", "valeur": 3 } })),
        (DroitIa::Envoi, json!({ "type": "envoi" })),
        (DroitIa::Dossiers, json!({ "type": "retirer_source", "source": "absente" })),
        (DroitIa::Reglages, json!({ "type": "changer_preference", "preference": { "nom": "theme", "valeur": "clair" } })),
    ]
}

#[test]
fn chaque_case_decochee_ferme_ses_actions_et_elles_seules() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    let essais = une_par_droit(&video);
    let fermees = |phrase: &Result<Value, String>| phrase.as_ref().is_err_and(|p| p.contains("L'utilisateur ne laisse pas son IA"));
    assert_eq!(essais.len() + 1, DroitIa::TOUS.len(), "un droit n'est pas essayé (annuler l'est plus bas)");
    for (droit, _) in &essais {
        porte.refuser(&[*droit]);
        for (autre, action) in &essais {
            // Retirer la vidéo ôterait le sujet des autres essais.
            if autre != droit && *autre == DroitIa::Retirer {
                continue;
            }
            assert_eq!(fermees(&porte.une(action.clone())), autre == droit, "{droit:?} fermé, {autre:?} demandé");
        }
    }
    let phrase = porte.une(essais[8].1.clone());
    assert!(phrase.is_ok(), "rouvert avec la case : {phrase:?}");
}

#[test]
fn un_montage_suit_les_cases_videos_et_fabriquer() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    let changer = json!({ "type": "changer_montage", "video": video, "revision": 1, "geste": "silence", "aimant": true, "changements": [{ "quoi": "plans_muets", "muets": true }] });
    let exporter = json!({ "type": "exporter_montage", "video": video, "nom": "semis", "taille": "720p", "images_par_s": 30, "qualite": "legere" });
    let sur = |quoi: &str| json!({ "type": quoi, "video": video });
    for ferme in [DroitIa::Videos, DroitIa::Fabriquer] {
        porte.refuser(&[ferme]);
        porte.une(sur("lire_montage")).unwrap();
        for (droit, demande) in [(DroitIa::Videos, sur("monter")), (DroitIa::Fabriquer, changer.clone()), (DroitIa::Fabriquer, sur("reprendre_montage")), (DroitIa::Fabriquer, exporter.clone())] {
            assert_eq!(porte.une(demande.clone()).is_err_and(|p| p.contains("ne laisse pas son IA")), droit == ferme, "{ferme:?} fermé : {demande}");
        }
    }
}

/// Une IA qui répondrait à la place de la fenêtre remettrait à zéro ce qu'elle dessine.
#[test]
fn seule_la_fenetre_dessine_un_export() {
    let porte = Porte::ouverte(Banc::pret());
    for demande in [json!({ "type": "commencer_export", "travail": "t", "secours": false }), json!({ "type": "finir_export", "travail": "t", "images": 1, "panne": null })] {
        let phrase = porte.une(demande).unwrap_err();
        assert!(phrase.contains("Seule la fenêtre de Régie dessine"), "{phrase}");
    }
}

#[test]
fn tout_est_permis_au_depart() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    for (droit, action) in une_par_droit(&video) {
        let rendu = porte.une(action);
        assert!(!rendu.as_ref().is_err_and(|p| p.contains("L'utilisateur")), "{droit:?} : {rendu:?}");
    }
}

#[test]
fn une_ia_ne_touche_pas_a_ses_cases() {
    let porte = Porte::ouverte(Banc::pret());
    porte.refuser(&[DroitIa::Jeter]);
    let phrase = porte.une(json!({ "type": "changer_preference", "preference": { "nom": "refus_ia", "valeur": [] } })).unwrap_err();
    assert!(phrase.contains("Seul l'utilisateur choisit ce que son IA a le droit de faire"), "{phrase}");
    let phrase = porte.une(jeter()).unwrap_err();
    assert!(phrase.contains("la corbeille") && phrase.contains("catégorie IA"), "{phrase}");
}

/// Le même geste par l'outil qui lui est propre, sans passer par un lot.
#[test]
fn les_outils_a_un_seul_geste_obeissent_aussi() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    porte.refuser(&[DroitIa::Textes, DroitIa::Videos]);
    for demande in [
        json!({ "type": "ecrire_legende", "video": video, "reseau": "tiktok", "texte": "Enfin" }),
        json!({ "type": "creer_video", "titre": "Neuve", "idee": null }),
        idee("Une idée"),
    ] {
        let phrase = porte.refus(demande);
        assert!(phrase.contains("L'utilisateur ne laisse pas son IA"), "{phrase}");
    }
}

/// Un dossier désigné entre avant que l'action ne se fasse : le droit se vérifie donc aussi là, même pour une simple lecture.
#[test]
fn sans_le_droit_des_dossiers_aucun_lieu_n_entre() {
    let dossier = tempfile::tempdir().unwrap();
    let porte = Porte::ouverte(Banc::pret());
    porte.refuser(&[DroitIa::Dossiers]);
    let phrase = porte.une(json!({ "type": "examiner_source", "lieu": dossier.path(), "decoupe": null })).unwrap_err();
    assert!(phrase.contains("désigner des dossiers"), "{phrase}");
}

#[test]
fn ce_qu_il_refuse_se_lit_dans_a_faire() {
    let porte = Porte::ouverte(Banc::pret());
    assert!(porte.lire(json!({ "type": "a_faire" }))["l_utilisateur_ne_te_laisse_pas"].is_null());
    porte.refuser(&[DroitIa::Vider]);
    let refus = porte.lire(json!({ "type": "a_faire" }))["l_utilisateur_ne_te_laisse_pas"].clone();
    assert!(refus[0].as_str().is_some_and(|r| r.contains("vider l'historique")), "{refus}");
}

/// Sans le droit d'annuler, une IA ne défait que ce qu'une IA a fait, et ne refait que ce qu'une IA a défait.
#[test]
fn sans_le_droit_d_annuler_elle_ne_defait_que_ses_gestes() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    let nommer = |titre: &str| json!({ "type": "renommer", "video": video, "titre": titre });
    let titre = || porte.fiche(&video).titre;
    let annuler = |action: Value| json!({ "type": "annuler", "action": action });
    porte.ok(nommer("De l'utilisateur"));
    let sienne = porte.historique()[0].id.clone();
    porte.refuser(&[DroitIa::Annuler]);

    let phrase = porte.une(annuler(json!(sienne))).unwrap_err();
    assert!(phrase.contains("annuler ou rétablir"), "{phrase}");
    assert!(porte.une(annuler(Value::Null)).unwrap_err().contains("plus rien à annuler"));
    assert!(porte.une(json!({ "type": "revenir_a", "video": video, "action": null })).unwrap_err().contains("annuler ou rétablir"));
    assert_eq!(titre(), "De l'utilisateur");

    porte.lire(agir("Nommer", vec![nommer("De l'IA")]));
    let lot = porte.historique()[0].id.clone();
    porte.une(annuler(json!(lot))).unwrap();
    assert_eq!(titre(), "De l'utilisateur");
    porte.une(json!({ "type": "retablir", "action": lot })).unwrap();
    assert_eq!(titre(), "De l'IA");
    // Revenir au départ passerait par le titre de l'utilisateur : tout ou rien, son propre geste n'est pas défait non plus.
    assert!(porte.une(json!({ "type": "revenir_a", "video": video, "action": null })).unwrap_err().contains("annuler ou rétablir"));
    assert_eq!(titre(), "De l'IA");

    // Annulé par l'utilisateur, ce geste d'IA l'est pour de bon : elle ne le refait pas.
    porte.ok(annuler(json!(lot)));
    assert!(porte.une(json!({ "type": "retablir", "action": lot })).is_err());
    assert!(porte.une(json!({ "type": "retablir", "action": null })).is_err());
    assert_eq!(titre(), "De l'utilisateur");
}

/// Un geste de l'utilisateur annulé par une IA reste à rétablir, même quand il a travaillé depuis sans le voir.
#[test]
fn ce_qu_une_ia_annule_ne_se_perd_pas() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let porte = Porte::ouverte(banc);
    porte.ok(json!({ "type": "ecrire_legende", "video": video, "reseau": "tiktok", "texte": "La sienne" }));
    let sienne = porte.historique()[0].id.clone();
    porte.une(json!({ "type": "annuler", "action": sienne })).unwrap();
    porte.ok(json!({ "type": "renommer", "video": video, "titre": "Autre" }));
    // La fiche a changé depuis : il annule d'abord son dernier geste, comme pour toute action.
    porte.ok(json!({ "type": "annuler", "action": null }));
    porte.ok(json!({ "type": "retablir", "action": sienne }));
    assert_eq!(porte.fiche(&video).legendes.values().next().map(String::as_str), Some("La sienne"));
}

/// Une liste abîmée à la main ne rouvre rien : elle ferme tout, et l'écran le montre.
#[test]
fn des_cases_illisibles_refusent_tout() {
    for (abimee, attendus) in [(json!("tout"), DroitIa::TOUS.to_vec()), (json!(["jeter", "un droit de plus tard"]), vec![DroitIa::Jeter])] {
        let mut disque = serde_json::to_value(regie_formats::Preferences::default()).unwrap();
        disque["refus_ia"] = abimee;
        let lues: regie_formats::Preferences = serde_json::from_value(disque).unwrap();
        assert_eq!(lues.refus_ia.into_iter().collect::<Vec<_>>(), attendus);
    }
}

/// Fermer puis rouvrir aussitôt : le lot d'avant ne reprend pas dans la porte neuve.
#[test]
fn rouvrir_la_porte_ne_relance_pas_un_lot_arrete() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(40);
    let porte = Porte::ouverte(banc);
    // La fermeture n'attend pas plus de deux secondes un lot occupé : la troisième vidéo la dépasse, et le lot reprend la porte rouverte.
    let dites = AtomicU32::new(0);
    porte.regie.ecouter(Box::new(move |evenement| {
        if matches!(evenement, Evenement::Videos { .. }) {
            let troisieme = dites.fetch_add(1, Ordering::Relaxed) == 2;
            std::thread::sleep(Duration::from_millis(if troisieme { 3_000 } else { 5 }));
        }
    }));
    let adresse = porte.adresse();
    let lot = agir("Titres", ids.iter().map(|id| json!({ "type": "renommer", "video": id, "titre": "Touchée" })).collect());
    let touchees = || ids.iter().filter(|id| porte.fiche(id).titre == "Touchée").count();
    std::thread::scope(|fils| {
        let demande = fils.spawn(|| demander_a(&adresse, &lot));
        while touchees() < 3 {
            std::thread::sleep(Duration::from_millis(5));
        }
        porte.basculer(false);
        porte.basculer(true);
        let a_la_fermeture = touchees();
        let _coupee = demande.join();
        std::thread::sleep(Duration::from_millis(1_500));
        assert_eq!(touchees(), a_la_fermeture);
        assert!(a_la_fermeture < ids.len());
    });
}
