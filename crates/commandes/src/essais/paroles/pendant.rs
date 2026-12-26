//! Ce qui change, s'arrête ou se casse pendant une écoute. Ni paroles fausses, ni fichier de passage, ni programme oublié.
use super::*;
use crate::essais::historique::{actions, basculer};
use crate::essais::plateau::vivant;
use regie_formats::{CodeErreur, GenreTravail};

/// Une écoute arrêtée au milieu, prête à repartir quand `bloque` s'en va.
fn en_route() -> (Scene, Travail) {
    let scene = Scene::prete();
    scene.regler("bloque");
    let travail = scene.ecouter().unwrap();
    scene.attendre_le_programme();
    (scene, travail)
}

fn repartir(scene: &Scene, travail: Travail) -> EtatTravail {
    scene.deregler("bloque");
    scene.fin(Ok(travail))
}

fn rien_d_ecrit(scene: &Scene) {
    assert_eq!((scene.fichier().exists(), scene.rangement()), (false, vec![NOM.to_owned()]));
}

#[test]
fn arretee_elle_ne_laisse_ni_programme_ni_fichier() {
    let (scene, travail) = en_route();
    // Redemandée, c'est la même.
    assert_eq!(scene.ecouter().unwrap().id, travail.id);
    assert_eq!(scene.rangement(), ["ecoute.wav", NOM]);
    scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
    assert_eq!(scene.fin(Ok(travail)), EtatTravail::Arrete);
    assert!(!vivant(&scene.faux("numero")));
    rien_d_ecrit(&scene);
    scene.deregler("bloque");
    scene.reecouter();
}

#[test]
fn en_echec_elle_garde_les_paroles_d_avant() {
    let scene = Scene::prete().ecoutee();
    let avant = scene.ecoute();
    let ratee = echec("L'écoute n'a pas abouti. Recommence. Si elle échoue encore, efface le modèle dans Réglages, puis télécharge-le à nouveau.");
    scene.regler("echoue");
    assert_eq!(scene.fin(scene.ecouter()), ratee);
    scene.deregler("echoue");
    scene.entendra(b"{ pas du json".to_vec());
    assert_eq!(scene.fin(scene.ecouter()), ratee);
    assert_eq!((scene.ecoute(), scene.rangement()), (avant, vec![NOM.to_owned()]));
}

/// Un arrêt brutal a laissé le résultat d'une autre vidéo : il ne se lit pas comme celui de celle-ci.
#[test]
fn le_reste_d_une_ecoute_coupee_ne_se_lit_jamais() {
    let scene = Scene::prete();
    for reste in ["ecoute.json", "ecoute.wav"] {
        fs::write(scene.banc.chemin("ordi/modeles").join(reste), deux_phrases()).unwrap();
    }
    fs::write(scene.faux("whisper-cli"), "#!/bin/sh\nexit 0\n").unwrap();
    assert!(matches!(scene.fin(scene.ecouter()), EtatTravail::Echec { .. }));
    rien_d_ecrit(&scene);
}

#[test]
fn une_seule_a_la_fois_sur_l_ordinateur() {
    let (scene, travail) = en_route();
    scene.banc.poser("clips/autre/autre.mp4", media("film.mp4"), 5);
    scene.banc.relire();
    let autre = scene.travail(json!({ "type": "ecouter", "video": scene.banc.vue("autre").id, "langue": null })).unwrap();
    let seconde = || scene.banc.travaux().into_iter().find(|t| t.id == autre.id).unwrap().etat;
    assert_eq!(seconde(), EtatTravail::EnAttente);
    assert_eq!(fs::read_to_string(scene.faux("ecoutes")).unwrap().lines().count(), 1);
    assert_eq!(repartir(&scene, travail), EtatTravail::Fini { adresse: None });
    assert_eq!(scene.fin(Ok(autre)), EtatTravail::Fini { adresse: None });
    assert_eq!(scene.banc.travaux().iter().filter(|t| t.genre == GenreTravail::Ecoute).count(), 2);
}

#[test]
fn une_phrase_corrigee_pendant_l_ecoute_se_retrouve_a_l_annulation() {
    let scene = Scene::prete().ecoutee();
    drop(fs::remove_file(scene.faux("numero")));
    scene.regler("bloque");
    let travail = scene.ecouter().unwrap();
    scene.attendre_le_programme();
    scene.corriger(0, "Bonsoir à tous.").unwrap();
    assert_eq!(repartir(&scene, travail), EtatTravail::Fini { adresse: None });
    assert_eq!(scene.textes()[0], "Bonjour à tous.");
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.textes()[0], "Bonsoir à tous.");
}

/// Rendue à la nouvelle écoute, elle y serait dite deux fois, et cette écoute ne s'annulerait plus.
#[test]
fn une_phrase_retiree_pendant_l_ecoute_ne_revient_que_dans_la_sienne() {
    let scene = Scene::prete().ecoutee();
    let mut d_hier = scene.gardees();
    d_hier.ecoutees_le = "2026-01-01T10:00:00Z".into();
    fs::write(scene.fichier(), serde_json::to_vec(&d_hier).unwrap()).unwrap();
    drop(fs::remove_file(scene.faux("numero")));
    scene.regler("bloque");
    let travail = scene.ecouter().unwrap();
    scene.attendre_le_programme();
    let retrait = scene.corriger(0, "").unwrap().action;
    assert_eq!(repartir(&scene, travail), EtatTravail::Fini { adresse: None });
    let reecoutees = scene.gardees();
    let annulables: Vec<bool> = actions(&scene.banc, Some(&scene.id)).iter().take(2).map(|a| a.annulable).collect();
    assert_eq!(annulables, [true, false]);
    assert_eq!(code(scene.banc.agir(json!({ "type": "annuler", "action": retrait }))), CodeErreur::ChangeAilleurs);
    assert_eq!(scene.gardees(), reecoutees);
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.textes(), ["On plante des radis."]);
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.textes(), ["Bonjour à tous.", "On plante des radis."]);
}

#[test]
fn la_video_remplacee_en_route() {
    let (scene, travail) = en_route();
    let mut autre = media("film.mp4");
    autre.extend([0; 64]);
    fs::write(scene.banc.chemin(FILM), autre).unwrap();
    assert_eq!(repartir(&scene, travail), echec("Cette vidéo a changé pendant l'écoute. Recommence quand elle est finie."));
    rien_d_ecrit(&scene);
}

#[test]
fn la_video_retiree_en_route() {
    let (scene, travail) = en_route();
    scene.banc.ok(json!({ "type": "retirer_videos", "videos": [scene.id] }));
    assert_eq!(repartir(&scene, travail), echec("Cette vidéo n'est plus là. Reviens à la liste."));
    rien_d_ecrit(&scene);
}

#[test]
fn l_atelier_change_en_route() {
    let (scene, travail) = en_route();
    fs::create_dir(scene.banc.chemin("autre")).unwrap();
    let lieu = scene.banc.autoriser("autre");
    scene.banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }));
    assert_eq!(repartir(&scene, travail), echec("Un dossier de Régie a changé pendant ce travail. Reviens à cette vidéo, puis recommence."));
    rien_d_ecrit(&scene);
    assert!(!scene.banc.chemin("autre/paroles").exists());
}

#[test]
fn regie_se_ferme_en_route() {
    let (scene, _travail) = en_route();
    let debut = std::time::Instant::now();
    scene.banc.regie.fermer();
    assert!(debut.elapsed() < std::time::Duration::from_secs(5));
    assert!(!vivant(&scene.faux("numero")));
    rien_d_ecrit(&scene);
}

/// Rend la scène, le lot et son écoute arrêtée au milieu. `avec` : le lot a aussi écrit une légende.
fn lot_en_pleine_ecoute(avec: bool) -> (Scene, Id, Id) {
    use crate::auteur::{au_nom_de_l_ia, Lot};
    let scene = Scene::prete();
    scene.regler("bloque");
    let lot = Id::try_from("lot".to_owned()).unwrap();
    let travail = {
        let _ia = au_nom_de_l_ia(Some(Lot { id: lot.clone(), nom: "Finir".into() }));
        if avec {
            scene.banc.ok(json!({ "type": "ecrire_legende", "video": scene.id, "reseau": "tiktok", "texte": "Enfin" }));
        }
        scene.ecouter().unwrap()
    };
    scene.attendre_le_programme();
    (scene, lot, travail.id)
}

#[test]
fn un_lot_annule_arrete_l_ecoute_qu_il_a_lancee() {
    for avec in [true, false] {
        let (scene, lot, travail) = lot_en_pleine_ecoute(avec);
        let Reponse::Annuler(ligne) = scene.banc.ok(json!({ "type": "annuler", "action": lot })) else { unreachable!() };
        assert!(ligne.quoi == "Finir" && ligne.annulee, "{ligne:?}");
        scene.deregler("bloque");
        assert!(matches!(scene.banc.fin(&travail), EtatTravail::Arrete));
        assert!(scene.vues().ecoute.is_none());
        let Reponse::Historique(actions) = scene.banc.ok(json!({ "type": "historique", "video": null })) else { unreachable!() };
        assert!(actions.iter().all(|a| a.id != lot || a.annulee), "{actions:?}");
    }
}
