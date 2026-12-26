//! L'interrupteur, `porte.json`, le lancement et la fermeture.
use super::*;
use std::time::Duration;
use std::time::Instant;

/// Un autre essai peut reprendre le port un instant ; notre porte, restée ouverte, répondrait toujours.
fn port_rendu(port: u16) {
    crate::essais::fabrique::attendre("le port rendu", || TcpStream::connect(("127.0.0.1", port)).is_err().then_some(()));
}

#[test]
fn fermee_par_defaut_elle_n_a_ni_port_ni_adresse() {
    let porte = Porte::lancer(Banc::pret());
    assert_eq!(porte.vue(), PorteIaVue { ouverte: false, branchement: None, empechee: None, derniere_le: None });
    assert!(!porte.fichier().exists());
}

#[test]
fn ouverte_elle_repond_se_laisse_brancher_et_se_referme_sans_rien_laisser() {
    let porte = Porte::ouverte(Banc::pret());
    let vue = porte.vue();
    assert_eq!((vue.ouverte, vue.empechee, vue.derniere_le), (true, None, None));
    let branchement = vue.branchement.unwrap();
    assert!(branchement.commande.contains("claude-code") && branchement.reglage.contains("porte.json"), "{branchement:?}");
    let adresse = porte.adresse();
    assert!(!format!("{branchement:?}").contains(&adresse.jeton), "le jeton ne se copie pas");
    porte.lire(json!({ "type": "lire_idees" }));
    assert!(porte.vue().derniere_le.is_some());
    // Rallumée, elle ne change ni de port ni de jeton : l'IA qui l'utilise ne perd pas la main.
    porte.basculer(true);
    assert!(porte.adresse() == adresse);

    let vue = porte.basculer(false);
    assert_eq!((vue.ouverte, vue.branchement, vue.empechee), (false, None, None));
    assert!(!porte.fichier().exists());
    port_rendu(adresse.port);
    porte.basculer(true);
    let neuve = porte.adresse();
    assert!(neuve.jeton != adresse.jeton);
    assert!(demander_a(&AdressePorte { jeton: adresse.jeton, ..neuve }, &json!({ "type": "lire_idees" })).is_none(), "le jeton d'avant");
}

#[cfg(unix)]
#[test]
fn l_adresse_n_est_lisible_que_de_l_utilisateur_meme_a_la_place_d_une_autre() {
    use std::os::unix::fs::PermissionsExt;
    let banc = Banc::pret();
    fs::write(banc.chemin("ordi/porte.json"), "{}").unwrap();
    fs::set_permissions(banc.chemin("ordi/porte.json"), fs::Permissions::from_mode(0o666)).unwrap();
    let porte = Porte::ouverte(banc);
    assert_eq!(fs::metadata(porte.fichier()).unwrap().permissions().mode() & 0o777, 0o600);
    // À côté, la copie d'une écriture coupée en route n'est pas plus lisible.
    crate::ecriture::coupure::apres(Some(1));
    let rate = crate::ecriture::ecrire_secret(&porte.chemin("ordi/secret"), b"secret");
    crate::ecriture::coupure::apres(None);
    assert!(rate.is_err() && !porte.chemin("ordi/secret").exists());
}

#[test]
fn laissee_ouverte_elle_se_rouvre_au_lancement_avec_un_jeton_neuf() {
    let porte = Porte::ouverte(Banc::pret());
    let avant = porte.adresse();
    let debut = Instant::now();
    let _muette = relier(avant.port);
    porte.regie.fermer();
    assert!(debut.elapsed() < Duration::from_secs(5) && !porte.fichier().exists(), "une connexion ouverte ne retient pas Régie : {:?}", debut.elapsed());
    port_rendu(avant.port);
    let porte = porte.relancer();
    assert!(porte.vue().branchement.is_some() && porte.adresse().jeton != avant.jeton);
    porte.lire(json!({ "type": "lire_idees" }));
}

#[test]
fn une_adresse_restee_d_un_arret_brutal_s_efface_au_lancement() {
    let banc = Banc::pret();
    fs::write(banc.chemin("ordi/porte.json"), r#"{"version":1,"port":1,"jeton":"vieux"}"#).unwrap();
    let porte = Porte::lancer(banc);
    assert!(!porte.fichier().exists());
}

#[test]
fn empechee_elle_dit_pourquoi_et_l_interrupteur_reste_allume() {
    let Banc { dossier, regie } = Banc::pret();
    let regie = Arc::new(regie);
    regie.reprendre_porte_ia();
    let Ok(Reponse::OuvrirPorteIa(vue)) = regie.agir(action(json!({ "type": "ouvrir_porte_ia", "ouverte": true }))) else { unreachable!() };
    assert_eq!((vue.ouverte, vue.branchement), (true, None));
    assert!(vue.empechee.unwrap().contains("son propre programme"));
    regie.fermer();
    // Un dossier plein à la place de `porte.json` : le disque refuse, et Régie s'ouvre quand même.
    fs::create_dir_all(dossier.path().join("ordi/porte.json/plein")).unwrap();
    let porte = Porte::lancer(Banc { regie: ouvrir(dossier.path(), "ordi"), dossier });
    let vue = porte.vue();
    assert_eq!((vue.ouverte, vue.branchement), (true, None));
    let phrase = vue.empechee.unwrap();
    assert!(!phrase.contains("porte.json") && !phrase.contains(std::path::MAIN_SEPARATOR) && !phrase.is_empty(), "{phrase}");
    porte.ok(json!({ "type": "videos" }));
}

#[test]
fn eteinte_quand_le_disque_refuse_elle_se_ferme_quand_meme() {
    let porte = Porte::ouverte(Banc::pret());
    let port = porte.adresse().port;
    crate::ecriture::coupure::apres(Some(0));
    let rate = porte.agir(json!({ "type": "ouvrir_porte_ia", "ouverte": false }));
    crate::ecriture::coupure::apres(None);
    assert!(rate.is_err());
    assert!(!porte.vue().ouverte && TcpStream::connect(("127.0.0.1", port)).is_err());
}

#[test]
fn regie_fermee_n_ouvre_plus_rien() {
    let porte = Porte::ouverte(Banc::pret());
    porte.regie.fermer();
    assert!(porte.agir(json!({ "type": "ouvrir_porte_ia", "ouverte": true })).is_err());
    assert!(!porte.fichier().exists());
}

#[test]
fn coupee_pendant_une_demande_elle_la_finit_puis_se_ferme() {
    let porte = Porte::ouverte(Banc::pret());
    let adresse = porte.adresse();
    let (dire, entendre) = std::sync::mpsc::channel();
    porte.regie.ecouter(Box::new(move |evenement| {
        if matches!(evenement, Evenement::ParIa { .. }) {
            dire.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(300));
        }
    }));
    let note = json!({ "type": "noter_idee", "note": { "genre": "idee", "phrase": "Le lac", "notes": "", "etiquettes": [], "lien": "" } });
    std::thread::scope(|fils| {
        let demande = fils.spawn(|| demander_a(&adresse, &note));
        entendre.recv_timeout(Duration::from_secs(5)).unwrap();
        porte.basculer(false);
        assert!(TcpStream::connect(("127.0.0.1", adresse.port)).is_err() && !porte.fichier().exists());
        assert_eq!(demande.join().unwrap().unwrap().unwrap()["fait"], true, "ce qui est écrit se dit");
    });
}

/// Réveillée sans fenêtre, Régie se rendort d'après cette réponse.
#[test]
fn regie_sert_une_ia_tant_que_la_porte_est_ouverte_et_qu_on_y_passe() {
    let (heure, rien) = (Duration::from_secs(3600), Duration::ZERO);
    let porte = Porte::lancer(Banc::pret());
    assert!(!porte.regie.sert_une_ia(heure), "porte fermée");
    porte.basculer(true);
    assert!(porte.regie.sert_une_ia(heure));
    std::thread::sleep(Duration::from_millis(50));
    assert!(!porte.regie.sert_une_ia(Duration::from_millis(40)));
    porte.lire(json!({ "type": "lire_idees" }));
    assert!(porte.regie.sert_une_ia(Duration::from_secs(5)) && !porte.regie.sert_une_ia(rien));
    porte.basculer(false);
    assert!(!porte.regie.sert_une_ia(heure));
}

/// Deux IA la réveillent ensemble : la seconde Régie n'a pas le dossier, elle ne prend pas la place de la première.
#[test]
fn deux_regie_ensemble_n_ont_qu_une_porte() {
    let porte = Porte::ouverte(Banc::pret());
    let adresse = porte.adresse();
    let seconde = Arc::new(ouvrir(porte.dossier.path(), "ordi").avec_programme_ia(PROGRAMME.into()));
    seconde.reprendre_porte_ia();
    let Reponse::PorteIa(vue) = seconde.agir(action(json!({ "type": "porte_ia" }))).unwrap() else { unreachable!() };
    assert!(vue.branchement.is_none() && vue.empechee.is_some(), "{vue:?}");
    seconde.fermer();
    assert_eq!(porte.adresse().jeton, adresse.jeton);
    porte.lire(json!({ "type": "a_faire" }));
}
