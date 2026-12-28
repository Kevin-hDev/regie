//! Les habitudes de l'utilisateur : ce qui se garde, ce qui se refuse, ce qu'elles changent.
use crate::{Lieux, Ordinateur, Programmes, Regie};
use regie_formats::bornes::{CACHE_GO, SOUS_TITRE_LIGNE_CARACTERES};
use regie_formats::{Action, Autorisation, CodeErreur, Erreur, Evenement, PremierJour, PreferencesVues, Reponse};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(super) struct Faux {
    au_demarrage: AtomicBool,
    demande: AtomicBool,
    pub decalage_s: i32,
}

impl Ordinateur for Faux {
    fn au_demarrage(&self) -> Result<bool, Erreur> {
        Ok(self.au_demarrage.load(Ordering::Relaxed))
    }
    fn changer_au_demarrage(&self, oui: bool) -> Result<(), Erreur> {
        self.au_demarrage.store(oui, Ordering::Relaxed);
        Ok(())
    }
    fn notifications(&self) -> Autorisation {
        if self.demande.load(Ordering::Relaxed) { Autorisation::Refusees } else { Autorisation::ADemander }
    }
    fn demander_notifications(&self) -> Result<(), Erreur> {
        self.demande.store(true, Ordering::Relaxed);
        Ok(())
    }
    fn decalage_s(&self) -> i32 {
        self.decalage_s
    }
}

fn ouvrir(dossier: &Path) -> Regie {
    let lieux = Lieux { donnees: dossier.join("donnees"), personnel: dossier.join("personnel") };
    Regie::ouvrir(lieux, Programmes::default(), "0.1.0").unwrap()
}

fn agir(regie: &Regie, action: Value) -> Result<PreferencesVues, Erreur> {
    match regie.agir(serde_json::from_value::<Action>(action).unwrap())? {
        Reponse::Preferences(vues) | Reponse::ChangerPreference(vues) | Reponse::OuvrirAuDemarrage(vues) | Reponse::DemanderNotifications(vues) => Ok(vues),
        autre => panic!("{autre:?}"),
    }
}

fn changer(regie: &Regie, nom: &str, valeur: Value) -> Result<PreferencesVues, Erreur> {
    agir(regie, json!({ "type": "changer_preference", "preference": { "nom": nom, "valeur": valeur } }))
}

#[test]
fn chaque_habitude_se_garde_d_une_ouverture_a_l_autre() {
    let dossier = tempfile::tempdir().unwrap();
    let regie = ouvrir(dossier.path());
    let voulues = [
        ("notifier_questions", json!(false)), ("notifier_travaux", json!(false)), ("notifier_sorties", json!(false)), ("notifier_version", json!(false)),
        ("rester_ouverte", json!(true)), ("theme", json!("clair")), ("premier_jour", json!("dimanche")), ("format_heure", json!("h12")), ("langue_parlee", json!("es")),
        ("sous_titres_caracteres", json!(20)), ("cache_go", json!(12)), ("sauvegardes_gardees", json!(30)),
        ("refus_ia", json!(["vider"])),
    ];
    let depart = serde_json::to_value(agir(&regie, json!({ "type": "preferences" })).unwrap().preferences).unwrap();
    assert_eq!(depart.as_object().unwrap().len(), voulues.len(), "une habitude n'est pas essayée");
    for (nom, valeur) in &voulues {
        assert_ne!(&depart[*nom], valeur);
        changer(&regie, nom, valeur.clone()).unwrap();
    }
    drop(regie);
    let relues = serde_json::to_value(agir(&ouvrir(dossier.path()), json!({ "type": "preferences" })).unwrap().preferences).unwrap();
    for (nom, valeur) in &voulues {
        assert_eq!(&relues[*nom], valeur, "{nom}");
    }
}

#[test]
fn hors_bornes_se_refuse_et_ne_change_rien() {
    let dossier = tempfile::tempdir().unwrap();
    let regie = ouvrir(dossier.path());
    for (nom, valeur) in [("sous_titres_caracteres", 15), ("sous_titres_caracteres", 43), ("cache_go", 0), ("cache_go", 51), ("sauvegardes_gardees", 0), ("sauvegardes_gardees", 61)] {
        assert_eq!(changer(&regie, nom, json!(valeur)).unwrap_err().code, CodeErreur::DemandeInvalide, "{nom} {valeur}");
    }
    assert_eq!(agir(&regie, json!({ "type": "preferences" })).unwrap().preferences, Default::default());
}

/// Un fichier retouché à la main, ou écrit par une version plus récente : le reste se garde.
#[test]
fn une_valeur_abimee_reprend_celle_du_depart_sans_perdre_les_autres() {
    let dossier = tempfile::tempdir().unwrap();
    let reglages = dossier.path().join("donnees/reglages.json");
    changer(&ouvrir(dossier.path()), "premier_jour", json!("samedi")).unwrap();
    let mut lus: Value = serde_json::from_slice(&fs::read(&reglages).unwrap()).unwrap();
    lus["porte_ia"] = json!(true);
    lus["preferences"]["cache_go"] = json!(9000);
    lus["preferences"]["sous_titres_caracteres"] = json!("beaucoup");
    lus["preferences"]["langue_parlee"] = json!("xx");
    lus["preferences"]["plus_tard"] = json!({ "a": 1 });
    fs::write(&reglages, lus.to_string()).unwrap();
    let regie = ouvrir(dossier.path());
    let vues = agir(&regie, json!({ "type": "preferences" })).unwrap().preferences;
    assert_eq!((vues.premier_jour, vues.cache_go, vues.sous_titres_caracteres, vues.langue_parlee), (PremierJour::Samedi, CACHE_GO, SOUS_TITRE_LIGNE_CARACTERES, None));
    assert!(regie.etat().unwrap().reglages.porte_ia);

    lus["preferences"] = json!("rien");
    fs::write(&reglages, lus.to_string()).unwrap();
    drop(regie);
    assert_eq!(agir(&ouvrir(dossier.path()), json!({ "type": "preferences" })).unwrap().preferences, Default::default());
}

#[test]
fn l_ordinateur_repond_lui_meme_et_sans_lui_regie_refuse() {
    let dossier = tempfile::tempdir().unwrap();
    let sans = ouvrir(dossier.path());
    assert_eq!(agir(&sans, json!({ "type": "preferences" })).unwrap().ordinateur, None);
    assert_eq!(agir(&sans, json!({ "type": "ouvrir_au_demarrage", "oui": true })).unwrap_err().code, CodeErreur::DemandeInvalide);
    assert!(agir(&sans, json!({ "type": "demander_notifications" })).is_err());
    drop(sans);

    let regie = ouvrir(dossier.path()).avec_ordinateur(Arc::new(Faux::default()));
    let dits = Arc::new(Mutex::new(0));
    let compte = Arc::clone(&dits);
    regie.ecouter(Box::new(move |evenement| if evenement == Evenement::Preferences { *compte.lock().unwrap() += 1 }));
    let vu = agir(&regie, json!({ "type": "ouvrir_au_demarrage", "oui": true })).unwrap().ordinateur.unwrap();
    assert_eq!((vu.au_demarrage, vu.notifications), (true, Autorisation::ADemander));
    assert_eq!(agir(&regie, json!({ "type": "demander_notifications" })).unwrap().ordinateur.unwrap().notifications, Autorisation::Refusees);
    assert_eq!(*dits.lock().unwrap(), 2);
    // Rien de tout cela n'est noté : l'ordinateur fait foi.
    let garde = fs::read_to_string(dossier.path().join("donnees/reglages.json")).unwrap_or_default();
    assert!(!garde.contains("demarrage"), "{garde}");
}

/// La question du système se pose quand on allume une notification, jamais quand on l'éteint ; impossible, le choix est gardé quand même.
#[test]
fn allumer_une_notification_demande_le_droit_d_en_montrer() {
    struct Muet;
    impl Ordinateur for Muet {
        fn au_demarrage(&self) -> Result<bool, Erreur> {
            Ok(false)
        }
        fn changer_au_demarrage(&self, _oui: bool) -> Result<(), Erreur> {
            Ok(())
        }
        fn notifications(&self) -> Autorisation {
            Autorisation::ADemander
        }
        fn demander_notifications(&self) -> Result<(), Erreur> {
            Err(Erreur::new(CodeErreur::DemandeInvalide, "pas maintenant"))
        }
        fn decalage_s(&self) -> i32 {
            0
        }
    }
    let dossier = tempfile::tempdir().unwrap();
    let regie = ouvrir(dossier.path()).avec_ordinateur(Arc::new(Faux::default()));
    let notifications = |vues: PreferencesVues| vues.ordinateur.unwrap().notifications;
    for (nom, valeur) in [("notifier_travaux", json!(false)), ("rester_ouverte", json!(true))] {
        assert_eq!(notifications(changer(&regie, nom, valeur).unwrap()), Autorisation::ADemander);
    }
    assert_eq!(notifications(changer(&regie, "notifier_travaux", json!(true)).unwrap()), Autorisation::Refusees);
    drop(regie);

    let regie = ouvrir(dossier.path()).avec_ordinateur(Arc::new(Muet));
    changer(&regie, "notifier_sorties", json!(false)).unwrap();
    assert!(changer(&regie, "notifier_sorties", json!(true)).unwrap().preferences.notifier_sorties);
}
