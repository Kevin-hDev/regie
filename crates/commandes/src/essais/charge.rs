//! Deux mille vidéos : les chiffres du rapport. À lancer en `--release`, seul : `cargo test --release -- --ignored charge --nocapture`.
use super::*;
use std::time::Instant;

fn chrono<T>(quoi: &str, action: impl FnOnce() -> T) -> T {
    let debut = Instant::now();
    let rendu = action();
    println!("{quoi:<45} {:>8.1} ms", debut.elapsed().as_secs_f64() * 1000.0);
    rendu
}

#[test]
#[ignore = "mesure, pas une vérification"]
fn deux_mille_videos_en_deux_mille_sous_dossiers() {
    let banc = Banc::sans_source();
    for i in 0..2000 {
        let dossier = format!("clips/vidéo {i:04}");
        // Assez gros pour que le repère lise deux bouts, comme sur un vrai fichier.
        banc.poser(&format!("{dossier}/film.mp4"), format!("{i}").repeat(60_000), i);
        banc.poser(&format!("{dossier}/script.txt"), format!("Le script numéro {i}"), i);
        banc.poser(&format!("{dossier}/legende.txt"), "#mots #clés", i);
    }
    chrono("examiner_source", || banc.examiner("clips", None));
    assert_eq!(chrono("ajouter_source (2 000 fiches)", || banc.ajouter("clips", "dossier")).ajoutees, 2000);
    chrono("videos, première", || banc.videos());
    let deuxieme = Instant::now();
    assert_eq!(chrono("videos, ensuite", || banc.videos()).len(), 2000);
    assert!(cfg!(debug_assertions) || deuxieme.elapsed().as_millis() < 100, "videos dépasse 100 ms");
    chrono("relire_sources, première", || banc.relire());
    let seconde = Instant::now();
    let bilan = chrono("relire_sources, seconde", || banc.relire());
    assert!((bilan.ajoutees, bilan.introuvables) == (0, 0));
    assert!(cfg!(debug_assertions) || seconde.elapsed().as_secs_f64() < 2.0, "la seconde relecture dépasse 2 s");
    let recherche = json!({ "type": "rechercher", "texte": "numéro 1999" });
    chrono("rechercher dans 2 000 scripts et légendes", || banc.ok(recherche));

    // La même chose pendant que FFprobe travaille : deux mille fichiers à mesurer.
    banc.regie.fermer();
    let banc = Banc { regie: ouvrir_avec(banc.dossier.path(), "ordi", super::plateau::programmes()), dossier: banc.dossier };
    chrono("demarrage", || banc.ok(json!({ "type": "demarrage" })));
    chrono("videos, première, avec FFmpeg", || banc.videos());
    std::thread::sleep(std::time::Duration::from_secs(1));
    let pendant = Instant::now();
    chrono("videos, pendant les mesures", || banc.videos());
    assert!(cfg!(debug_assertions) || pendant.elapsed().as_millis() < 100, "videos dépasse 100 ms pendant les mesures");
    assert!(banc.travaux().iter().any(|t| matches!(t.etat, regie_formats::EtatTravail::EnCours { .. })));
    chrono("fermer, pendant les mesures", || banc.regie.fermer());
}

#[test]
#[ignore = "mesure, pas une vérification"]
fn ouvrir_deux_mille_videos_et_mille_elements_puis_lister_cent_actions() {
    let mut banc = Banc::pret();
    let ids = banc.poser_fiches(2000);
    // Cinquante retours sur chacune, comme dans un atelier qui a vécu.
    let modele = |i: usize| -> regie_formats::Retour { serde_json::from_value(json!({ "id": format!("r{i}"), "instant_s": 1.5, "texte": "Le texte arrive trop tard sur la voix, avance-le un peu.", "point": null, "etat": "fait", "reponse": "Avancé.", "par": "ia", "cree_le": maintenant() })).unwrap() };
    for id in &ids {
        banc.ailleurs(id, |f| f.retours = (0..50).map(modele).collect());
    }
    fs::create_dir_all(banc.chemin("Regie/Données de Régie/bibliotheque")).unwrap();
    for i in 0..1000 {
        let element = super::bibliotheque::element(&format!("son{i:04}"));
        fs::write(banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{}.json", element.id)), serde_json::to_vec_pretty(&element).unwrap()).unwrap();
    }
    chrono("fermer, rouvrir, 2 000 fiches et 1 000 éléments", || banc.relancer());
    for i in 0..100 {
        banc.ok(json!({ "type": "renommer", "video": ids[0], "titre": format!("Titre {i}") }));
    }
    let lister = |video: Value| json!({ "type": "historique", "video": video });
    let montrees = chrono("historique d'une vidéo, 100 actions", || super::historique::actions(&banc, Some(&ids[0])));
    assert_eq!((montrees.len(), montrees.iter().filter(|a| a.annulable).count()), (100, 1));
    chrono("historique de toutes, 100 actions", || banc.ok(lister(json!(null))));
    chrono("annuler", || banc.ok(json!({ "type": "annuler", "action": null })));
    chrono("rétablir", || banc.ok(json!({ "type": "retablir", "action": null })));
    chrono("revenir au début, 100 bascules", || banc.ok(json!({ "type": "revenir_a", "video": ids[0], "action": null })));
}

/// Lister sous 100 ms, ouvrir une fiche sous 50 ms hors relecture des preuves.
#[test]
#[ignore = "mesure, pas une vérification"]
fn lister_mille_elements_dont_se_servent_deux_mille_videos() {
    let mut banc = Banc::avec(super::plateau::programmes());
    fs::create_dir_all(banc.chemin("videos")).unwrap();
    banc.ajouter("videos", "dossier");
    let ids = banc.poser_fiches(2000);
    fs::create_dir_all(banc.chemin("Regie/Données de Régie/bibliotheque")).unwrap();
    let elements: Vec<Id> = (0..1000_u32).map(|i| {
        // Quatre octets après la fin de l'image : assez pour que chacune soit unique.
        let (contenu, image) = ([super::collection::image(1), i.to_le_bytes().to_vec()].concat(), i % 4 == 0);
        let empreinte = crate::reperes::empreinte(&contenu);
        let id = Id::try_from(empreinte[..40].to_owned()).unwrap();
        let mut element = super::bibliotheque::element(id.as_str());
        (element.fichier, element.octets, element.empreinte) = (format!("{i}.png"), contenu.len() as u64, empreinte);
        element.rayon = if image { regie_formats::Rayon::Image } else { regie_formats::Rayon::Musique };
        fs::create_dir_all(banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}"))).unwrap();
        fs::write(banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}/{i}.png")), contenu).unwrap();
        fs::write(banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}.json")), serde_json::to_vec_pretty(&element).unwrap()).unwrap();
        id
    }).collect();
    for (i, id) in ids.iter().enumerate() {
        banc.ailleurs(id, |f| (f.musique.choix, f.musique.deja) = (regie_formats::ChoixMusique::DejaDedans, (0..5).map(|j| elements[(i * 7 + j * 131) % 1000].clone()).collect()));
    }
    banc.relancer();
    banc.regie.fermer();
    banc.regie = ouvrir_avec(banc.dossier.path(), "ordi", super::plateau::programmes());
    banc.ok(json!({ "type": "demarrage" }));
    let vus = chrono("bibliothèque, première liste, 250 vignettes à tirer", || banc.bibliotheque());
    assert!(vus.len() == 1000 && vus.iter().all(|v| v.adresse.is_some()) && vus.iter().map(|v| v.videos).sum::<u32>() == 10_000);
    chrono("les 250 vignettes", || banc.au_calme());
    let suivante = Instant::now();
    let vus = chrono("bibliothèque, liste suivante, vignettes prêtes", || banc.bibliotheque());
    assert!(cfg!(debug_assertions) || suivante.elapsed().as_millis() < 100, "la bibliothèque dépasse 100 ms");
    assert_eq!(vus.iter().filter(|v| v.vignette.is_some()).count(), 250);
    (0..20).for_each(|i| banc.poser(&format!("achats/{i}.pdf"), vec![i as u8; 1024 * 1024], 1));
    let noms: Vec<String> = (0..20).map(|i| format!("achats/{i}.pdf")).collect();
    banc.preuves(&elements[0], &noms.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    chrono("une fiche, 20 preuves de 1 Mo lues la première fois", || banc.element(&elements[0]));
    let fiche = Instant::now();
    assert_eq!(chrono("une fiche, preuves déjà lues", || banc.element(&elements[0])).videos.len(), 10);
    assert!(cfg!(debug_assertions) || fiche.elapsed().as_millis() < 50, "une fiche dépasse 50 ms");
}

/// Critère 9 de la musique : l'état de la pose se lit sur chaque ligne de la liste.
#[test]
#[ignore = "mesure, pas une vérification"]
fn deux_mille_videos_dont_deux_cents_posees() {
    use super::plateau::{media, programmes};
    let mut banc = Banc::avec(programmes());
    for i in 0..2000 {
        let film = if i < 200 { media("film.mp4") } else { format!("{i}").repeat(60_000).into_bytes() };
        banc.poser(&format!("clips/vidéo {i:04}/film.mp4"), film, i);
    }
    banc.ajouter("clips", "dossier");
    super::poser::ranger(&banc, "calme");
    let fiches = banc.fiches();
    let posees: Vec<Id> = (0..200).map(|i| fiches[&format!("vidéo {i:04}")].id.clone()).collect();
    chrono("200 réglages et 200 poses", || for id in &posees {
        banc.regler(id, "ajouter", super::poser::a(-19.0)).unwrap();
        banc.poser_la_musique(id);
    });
    let toutes: Vec<&Id> = fiches.values().map(|f| &f.id).collect();
    for cent in toutes.chunks(100) {
        banc.ok(json!({ "type": "classer", "videos": cent, "etape": { "type": "en_cours", "liste": "video-courte", "etape": "finition" } }));
    }
    // Sans mesures en route, qui brouilleraient le chiffre ; puis rouverte, sans rien avoir lu des fichiers.
    banc.relancer();
    let lister = |quoi: &str| {
        let debut = Instant::now();
        let vues = chrono(quoi, || banc.videos());
        let ms = debut.elapsed().as_millis();
        let musique = regie_formats::Exigence::Musique;
        assert_eq!((vues.len(), vues.iter().filter(|v| v.manque.iter().all(|m| m.quoi != musique)).count()), (2000, 200));
        assert!(cfg!(debug_assertions) || ms < 100, "{quoi} : {ms} ms");
    };
    lister("videos, première, 200 posées");
    lister("videos, ensuite, 200 posées");
    chrono("ouvrir une vidéo posée, première", || banc.detail("vidéo 0000"));
    chrono("ouvrir une vidéo posée, ensuite", || banc.detail("vidéo 0000"));
    lister("videos, une vidéo ouverte, 200 posées");
}

/// La liste demande le contrôle : il se refait à chaque lecture, sur ce qui est déjà mesuré.
#[test]
#[ignore = "mesure, pas une vérification"]
fn cinq_mille_videos_dont_deux_cents_a_controler() {
    use super::plateau::{media, programmes};
    let mut banc = Banc::avec(programmes());
    for i in 0..regie_formats::bornes::VIDEOS_MAX as u64 {
        let film = if i < 200 { media("film.mp4") } else { format!("{i}").repeat(60_000).into_bytes() };
        banc.poser(&format!("clips/vidéo {i:04}/film.mp4"), film, i);
        banc.poser(&format!("clips/vidéo {i:04}/couverture.png"), super::collection::image(1), i);
        banc.poser(&format!("clips/vidéo {i:04}/legende.txt"), "Le lac au matin", i);
    }
    banc.ajouter("clips", "dossier");
    let mut fiche = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap();
    fiche.listes[0].etapes.iter_mut().find(|e| e.id.as_str() == "prete").unwrap().exigences.push(regie_formats::Exigence::Controle);
    let modele = regie_formats::CompteType::de(regie_formats::Modele::VideoCourte);
    let compte = regie_formats::Compte { id: fiche.listes[0].id.clone(), nom: "Un compte".into(), reseaux: modele.reseaux, autre: String::new(), son: modele.son, fige_s: modele.fige_s, heure: None };
    banc.ok(json!({ "type": "changer_listes", "listes": fiche.listes }));
    banc.ok(json!({ "type": "changer_comptes", "comptes": [compte] }));
    let fiches = banc.fiches();
    let deux_cents: Vec<Id> = (0..200).map(|i| fiches[&format!("vidéo {i:04}")].id.clone()).collect();
    for cent in deux_cents.chunks(100) {
        banc.ok(json!({ "type": "classer", "videos": cent, "etape": { "type": "en_cours", "liste": "video-courte", "etape": "finition" } }));
    }
    chrono("200 mesures", || for i in 0..200 {
        super::fabrique::attendre("la mesure", || banc.detail(&format!("vidéo {i:04}")).controle.filter(|c| c.analyse == regie_formats::EtatAnalyse::Faite));
    });
    banc.relancer();
    let lister = |quoi: &str, borne_ms: u128| {
        let debut = Instant::now();
        let vues = chrono(quoi, || banc.videos());
        let ms = debut.elapsed().as_millis();
        assert_eq!(vues.iter().filter(|v| v.manque.iter().any(|m| m.quoi == regie_formats::Exigence::Controle)).count(), 200);
        assert!(cfg!(debug_assertions) || ms < borne_ms, "{quoi} : {ms} ms");
    };
    lister("videos, première, 5 000 dont 200 contrôlées", 500);
    lister("videos, ensuite, 5 000 dont 200 contrôlées", 250);
}
