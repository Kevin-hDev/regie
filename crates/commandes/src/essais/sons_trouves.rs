//! Les sons des dossiers reliés : lesquels se montrent, sans en écrire un seul ni créer de vidéo.
use super::collection::son;
use super::fabrique::attendre;
use super::historique::basculer;
use super::plateau::{media, programmes};
use super::*;
use regie_formats::bornes::{SONS_PAGE, SONS_TROUVES_MAX};
use regie_formats::{Bilan, Evenement, Rayon, SonsTrouves};

impl Banc {
    pub(super) fn ajouter_sons(&self, relatif: &str) -> Bilan {
        let lieu = self.autoriser(relatif);
        let demande = json!({ "type": "ajouter_source", "lieu": lieu, "nom": relatif, "decoupe": "fichier", "usage": "sons" });
        let Reponse::AjouterSource(bilan) = self.ok(demande) else { unreachable!() };
        bilan
    }

    pub(super) fn sons_trouves(&self, champs: Value) -> SonsTrouves {
        let mut demande = json!({ "type": "sons_trouves" });
        demande.as_object_mut().unwrap().extend(champs.as_object().unwrap().clone());
        let Reponse::SonsTrouves(trouves) = self.ok(demande) else { unreachable!() };
        trouves
    }

    pub(super) fn chemins_trouves(&self) -> Vec<String> {
        self.sons_trouves(json!({})).sons.into_iter().map(|s| s.chemin).collect()
    }
}

#[test]
fn la_piece_d_une_video_ne_se_propose_pas() {
    let banc = Banc::sans_source();
    banc.poser("clips/semis/film.mp4", "x", 1);
    banc.poser("clips/semis/pluie.wav", son(1), 1);
    banc.poser("clips/semis/orage.wav", son(2), 1);
    banc.ajouter("clips", "dossier");
    assert_eq!(banc.chemins_trouves(), ["semis/orage.wav", "semis/pluie.wav"]);
    let video = &banc.videos()[0].id;
    banc.ok(json!({ "type": "designer", "video": video, "role": "finale", "chemin": "semis/pluie.wav" }));
    assert_eq!(banc.chemins_trouves(), ["semis/orage.wav"]);
}

#[test]
fn ce_que_la_boite_a_outils_a_fabrique_ne_se_propose_pas() {
    let banc = Banc::sans_source();
    for nom in ["pluie.wav", "pluie volume réglé.m4a", "pluie converti 2.mp3", "orage converti.mp3"] {
        banc.poser(&format!("sons/{nom}"), son(1), 1);
    }
    banc.ajouter_sons("sons");
    // Sans son original, plus rien ne dit d'où vient le dernier.
    assert_eq!(banc.chemins_trouves(), ["orage converti.mp3", "pluie.wav"]);
}

#[test]
fn un_son_deja_dans_la_bibliotheque_ne_se_propose_pas_meme_range_sous_un_autre_nom() {
    let banc = Banc::sans_source();
    banc.poser("jardin/pluie.wav", son(1), 1);
    banc.poser("serre/pluie.wav", [son(2), vec![0]].concat(), 1);
    banc.poser("serre/pluie 2.wav", son(3), 1);
    banc.ajouter_sons("jardin");
    banc.ajouter_sons("serre");
    let restent = || banc.sons_trouves(json!({})).sons.into_iter().map(|s| format!("{}/{}", s.dossier, s.chemin)).collect::<Vec<_>>();
    assert_eq!(restent(), ["jardin/pluie.wav", "serre/pluie 2.wav", "serre/pluie.wav"]);
    banc.ajouter_elements("bruitage", &["jardin/pluie.wav"]);
    assert_eq!(restent(), ["serre/pluie 2.wav", "serre/pluie.wav"]);
    // Son nom est pris : il se range sous « pluie 2.wav », qui n'est pas l'autre.
    banc.ajouter_elements("bruitage", &["serre/pluie.wav"]);
    assert_eq!((restent(), banc.ranges()), (vec!["serre/pluie 2.wav".to_owned()], vec!["Bruitages/pluie 2.wav".into(), "Bruitages/pluie.wav".into()]));
}

#[test]
fn la_recherche_le_rayon_et_la_page_choisissent_ce_qui_se_montre() {
    let banc = Banc::sans_source();
    banc.poser("Mes sons/Musiques/L'été au jardin.mp3", son(1), 1);
    banc.poser("Mes sons/Voix-off/01.wav", son(2), 1);
    banc.poser("Mes sons/2026-12-24-orage_lointain.wav", son(3), 1);
    banc.ajouter_sons("Mes sons");
    let trouves = |champs: Value| banc.sons_trouves(champs).sons.into_iter().map(|s| (s.titre, s.dossier, s.rayon)).collect::<Vec<_>>();
    let [orage, ete, voix] = [("orage lointain", "Mes sons", Rayon::Bruitage), ("L'été au jardin", "Musiques", Rayon::Musique), ("01", "Voix-off", Rayon::Voix)].map(|(t, d, r)| (t.to_owned(), d.to_owned(), r));
    assert_eq!(trouves(json!({})), [orage.clone(), ete.clone(), voix.clone()]);
    assert_eq!(trouves(json!({ "rayon": "voix" })), [voix]);
    assert_eq!(trouves(json!({ "recherche": "jardin  ETE" })), [ete]);
    assert_eq!(trouves(json!({ "recherche": "orage", "rayon": "bruitage" })), [orage]);
    assert!(trouves(json!({ "recherche": "orage", "rayon": "musique" })).is_empty());
    assert!(trouves(json!({ "depuis": 3 })).is_empty() && trouves(json!({ "depuis": u32::MAX })).is_empty());
}

#[test]
fn trois_mille_bruitages_n_encombrent_ni_la_bibliotheque_ni_la_video_d_a_cote() {
    let banc = Banc::sans_source();
    banc.poser("clips/semis/film.mp4", "x", 1);
    (0..3000).for_each(|n| banc.poser(&format!("clips/Bruitages/clic {n:04}.wav"), format!("{n}"), 1));
    assert_eq!(banc.ajouter("clips", "dossier").ajoutees, 1);
    let avant = banc.fiches();
    assert_eq!((banc.relire().ajoutees, banc.fiches()), (0, avant));
    let page = |depuis: usize| banc.sons_trouves(json!({ "depuis": depuis }));
    let (premiere, derniere) = (page(0), page(2900));
    assert_eq!((premiere.sons.len(), premiere.total, premiere.tronque), (SONS_PAGE, 3000, false));
    assert_eq!((derniere.sons.len(), derniere.sons[99].titre.as_str()), (100, "clic 2999"));
    let toutes: std::collections::HashSet<_> = (0..15).flat_map(|n| page(n * SONS_PAGE).sons).map(|s| s.chemin).collect();
    assert_eq!((toutes.len(), banc.bibliotheque().len()), (3000, 0));
}

#[test]
fn au_dela_de_cinq_mille_sons_les_autres_ne_se_retiennent_pas_et_c_est_dit() {
    let banc = Banc::sans_source();
    (0..SONS_TROUVES_MAX - 1).for_each(|n| banc.poser(&format!("sons/{n:04}.wav"), "x", 1));
    (0..3).for_each(|n| banc.poser(&format!("autres/{n}.wav"), "x", 1));
    banc.ajouter_sons("sons");
    let compte = || {
        let vus = banc.sons_trouves(json!({}));
        (vus.total as usize, vus.tronque)
    };
    assert_eq!(compte(), (SONS_TROUVES_MAX - 1, false));
    banc.ajouter_sons("autres");
    assert_eq!(compte(), (SONS_TROUVES_MAX, true));
    banc.relire();
    assert_eq!(compte(), (SONS_TROUVES_MAX, true));
    // La place rendue sert à la relecture suivante.
    (0..2).for_each(|n| fs::remove_file(banc.chemin(&format!("sons/{n:04}.wav"))).unwrap());
    banc.relire();
    assert_eq!(compte(), (SONS_TROUVES_MAX, false));
}

#[test]
fn la_liste_s_annonce_quand_elle_change_et_seulement_la() {
    let mut banc = Banc::sans_source();
    banc.poser("sons/pluie.wav", son(1), 1);
    banc.ajouter_sons("sons");
    banc.relancer();
    // Rien ne s'écrit : à l'ouverture, il faut d'abord relire.
    let lecture = |banc: &Banc| {
        let vus = banc.sons_trouves(json!({}));
        (vus.total, vus.en_lecture)
    };
    assert_eq!(lecture(&banc), (0, true));
    let recu = banc.ecouter();
    let annonces = || recu.try_iter().filter(|e| matches!(e, Evenement::Bibliotheque)).count();
    banc.relire();
    assert_eq!((lecture(&banc), annonces()), ((1, false), 1));
    banc.relire();
    assert_eq!(annonces(), 0);
    banc.poser("sons/orage.wav", son(2), 1);
    banc.relire();
    assert_eq!((lecture(&banc), annonces()), ((2, false), 1));
    // Disque débranché, puis rebranché.
    fs::rename(banc.chemin("sons"), banc.chemin("parti")).unwrap();
    assert_eq!(banc.relire().sources_absentes, 1);
    assert_eq!((lecture(&banc), annonces()), ((0, false), 1));
    fs::rename(banc.chemin("parti"), banc.chemin("sons")).unwrap();
    banc.relire();
    assert_eq!((lecture(&banc), annonces()), ((2, false), 1));
}

#[test]
fn seule_la_page_montree_se_mesure_et_s_ecoute() {
    let banc = Banc::avec(programmes());
    banc.poser("sons/note.m4a", media("son.m4a"), 1);
    banc.poser("sons/faux.mp3", "du texte", 1);
    banc.ajouter_sons("sons");
    assert!(banc.travaux().is_empty());
    let recu = banc.ecouter();
    let note = |banc: &Banc| banc.sons_trouves(json!({ "recherche": "note" })).sons.remove(0);
    let adresse = note(&banc).adresse.unwrap();
    assert_eq!(banc.regie.media(&adresse).unwrap(), banc.chemin("sons/note.m4a"));
    let mesures = attendre("la durée", || note(&banc).mesures);
    assert!(mesures.duree_s > 0.0 && mesures.codec_son.is_some());
    attendre("l'annonce", || recu.try_iter().any(|e| matches!(e, Evenement::Bibliotheque)).then_some(()));
    // Illisible, il se montre quand même, et rien ne le remesure sans fin.
    banc.sons_trouves(json!({}));
    banc.au_calme();
    assert!(banc.sons_trouves(json!({})).sons.iter().any(|s| s.chemin == "faux.mp3" && s.mesures.is_none()));
    assert!(recu.try_iter().all(|e| !matches!(e, Evenement::Videos { videos: Some(_) })));
}

#[test]
fn un_dossier_de_sons_a_sa_place_avant_les_sons_des_dossiers_de_videos() {
    let banc = Banc::sans_source();
    banc.poser("clips/semis/film.mp4", "x", 1);
    (0..=SONS_TROUVES_MAX).for_each(|n| banc.poser(&format!("clips/Bruitages/{n:04}.wav"), "x", 1));
    banc.ajouter("clips", "dossier");
    (0..3).for_each(|n| banc.poser(&format!("airs/{n}.wav"), "x", 1));
    banc.ajouter_sons("airs");
    let compte = |recherche: &str| {
        let vus = banc.sons_trouves(json!({ "recherche": recherche }));
        (vus.total as usize, vus.tronque)
    };
    assert_eq!((compte("airs"), compte("")), ((3, true), (SONS_TROUVES_MAX, true)));
    banc.relire();
    assert_eq!((compte("airs"), compte("")), ((3, true), (SONS_TROUVES_MAX, true)));
}

#[test]
fn un_son_qui_s_ecrit_encore_ne_fait_pas_relire_la_liste_sans_fin() {
    let banc = Banc::sans_source();
    banc.poser("sons/prise.wav", son(1), 0);
    banc.ajouter_sons("sons");
    banc.sons_trouves(json!({}));
    let recu = banc.ecouter();
    for octets in 1..5 {
        fs::write(banc.chemin("sons/prise.wav"), vec![0; octets * 1000]).unwrap();
        assert_eq!(banc.sons_trouves(json!({})).total, 1);
    }
    assert!(recu.try_iter().all(|e| !matches!(e, Evenement::Bibliotheque)));
}

#[test]
fn un_dossier_revenu_attend_une_lecture_et_une_seule() {
    let banc = Banc::sans_source();
    banc.poser("sons/pluie.wav", son(1), 1);
    banc.ajouter_sons("sons");
    let (retirer, etat) = (json!({ "type": "retirer_source", "source": banc.sources()[0].id }), || (banc.sons_trouves(json!({})).total, banc.regie.un_dossier_attend()));
    // Avant la première lecture, celle de l'ouverture vient.
    banc.ok(retirer.clone());
    basculer(&banc, "annuler");
    assert!(!banc.regie.un_dossier_attend());
    banc.regie.relire_seule();
    assert_eq!(etat(), (1, false));
    // Tout de suite après une lecture, il se lit quand même.
    banc.ok(retirer.clone());
    banc.relire();
    basculer(&banc, "annuler");
    assert_eq!(etat(), (0, true));
    banc.regie.relire_seule();
    assert_eq!(etat(), (1, false));
    // La lecture échoue : elle ne recommence pas à chaque action.
    banc.ok(retirer);
    banc.relire();
    basculer(&banc, "annuler");
    let atelier = banc.chemin("Regie/Données de Régie/atelier.json");
    fs::rename(&atelier, banc.chemin("atelier.json")).unwrap();
    fs::create_dir(&atelier).unwrap();
    banc.regie.relire_seule();
    assert!(!banc.regie.un_dossier_attend());
}
