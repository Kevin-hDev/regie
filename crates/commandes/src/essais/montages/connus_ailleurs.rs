//! Le ménage, la bibliothèque, les étapes, la musique, la version finale et les sauvegardes connaissent les montages.
use super::*;
use crate::essais::menage::{contenu, poser};
use crate::essais::menage_jeter::{banc as banc_qui_jette, jeter, refuse};
use crate::fabriques::fraicheur::reglages_du_montage;
use regie_formats::{CodeErreur, EtatPose, Exigence, Fabrique, Role};

const DANS_SON_MONTAGE: &str = "La musique de cette vidéo se règle dans son montage.";

#[test]
fn un_fichier_de_montage_ne_se_jette_pas() {
    let banc = banc_qui_jette();
    let id = banc.poser_fiches(1).remove(0);
    poser(&banc, "videos/a.mp4", &contenu(1));
    poser(&banc, "videos/b.mp4", &contenu(1));
    // Sur le disque seulement, comme venu d'un autre ordinateur, après la recherche.
    banc.bilan();
    super::connus::monter(&banc, &id, "videos", &["b.mp4"]);
    refuse(&banc, "b.mp4", "La vidéo « Vidéo 0 » s'en sert.");
    let utilises: Vec<_> = banc.bilan().doublons[0].exemplaires.iter().filter_map(|f| f.utilise_par.clone()).collect();
    assert_eq!(utilises, ["Vidéo 0"]);
    banc.regie.etat().unwrap().atelier(&banc.regie.lieux.donnees).unwrap().montages.clear();
    refuse(&banc, "b.mp4", "La vidéo « Vidéo 0 » s'en sert.");
    let phrase = "Un montage ne se lit pas : Régie ne peut pas savoir s'il se sert de ce fichier.";
    let fichier = super::fichier(&banc, &id);
    let entier = fs::read_to_string(&fichier).unwrap();
    for abime in [entier[..entier.len() / 2].to_owned(), entier.replacen("\"version\":1", "\"version\":99", 1)] {
        fs::write(&fichier, abime).unwrap();
        assert_eq!(jeter(&banc, &["a.mp4"]).unwrap_err().message, phrase);
        assert!(banc.photo("corbeille").is_empty());
    }
    fs::write(&fichier, entier).unwrap();
    assert_eq!(jeter(&banc, &["a.mp4"]).unwrap().nombre, 1);
}

#[test]
fn un_son_du_montage_ne_se_retire_pas_de_la_bibliotheque() {
    let scene = Scene::montee();
    scene.refuse(json!({ "type": "retirer_elements", "elements": ["air"] }), CodeErreur::DemandeInvalide, "Une vidéo s'en sert encore. Remplace-le dans cette vidéo, puis recommence.");
    scene.banc.ok(json!({ "type": "retirer_elements", "elements": ["pas"] }));
}

#[test]
fn la_musique_d_une_video_montee_ne_se_regle_que_la() {
    let scene = Scene::montee();
    let video = &scene.id;
    for demande in [
        json!({ "type": "choisir_musique", "video": video, "choix": "sans", "deja": [] }),
        json!({ "type": "changer_musique", "video": video, "pistes": [], "geste": "ajouter" }),
        json!({ "type": "poser_musique", "video": video }),
    ] {
        scene.refuse(demande, CodeErreur::DemandeInvalide, DANS_SON_MONTAGE);
    }
}

#[test]
fn la_musique_ne_manque_plus_tant_qu_il_y_a_un_montage() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "en_cours", "liste": "video-courte", "etape": "finition" } }));
    let manque = || banc.videos()[0].manque.iter().any(|m| m.quoi == Exigence::Musique);
    assert!(manque());
    banc.ok(json!({ "type": "monter", "video": id }));
    assert!(!manque());
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert!(manque());
}

#[test]
fn la_version_finale_suit_le_montage() {
    let scene = Scene::montee();
    let trace = crate::montages::trace(&scene.montage()).unwrap();
    scene.banc.citer(&scene.id, |fiche| {
        // Sans son dossier, seule la fiche répond.
        fiche.source = Id::try_from("absente".to_owned()).unwrap();
        let finale = Fabrique { chemin: "finale.mp4".into(), empreintes: Vec::new(), depart: None, reglages: reglages_du_montage(&trace), element: None, le: maintenant() };
        fiche.fabriques.insert(Role::Finale, finale);
    });
    let pose = || {
        let Reponse::Video(detail) = scene.banc.ok(json!({ "type": "video", "video": scene.id })) else { unreachable!() };
        detail.musique.pose
    };
    assert_eq!(pose(), EtatPose::AJour);
    scene.changer("retirer", json!([{ "quoi": "retirer_plan", "id": "a" }])).unwrap();
    assert_eq!(pose(), EtatPose::Depassee);
}

#[test]
fn une_sauvegarde_rend_le_montage_et_une_video_retiree_le_garde() {
    let scene = Scene::montee();
    let banc = &scene.banc;
    let voulu = nu(scene.montage());
    let faite = banc.sauvegarder();
    scene.changer("retirer", json!([{ "quoi": "retirer_plan", "id": "a" }])).unwrap();
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": faite }));
    assert_eq!(nu(scene.montage()), voulu);
    banc.ok(json!({ "type": "retirer_videos", "videos": [scene.id] }));
    assert!(scene.fichier().exists());
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(nu(scene.montage()), voulu);
    // Écrit par une Régie plus récente, il ne se remplace pas.
    let recent = fs::read_to_string(scene.fichier()).unwrap().replacen("\"version\":1", "\"version\":99", 1);
    fs::write(scene.fichier(), &recent).unwrap();
    assert!(banc.agir(json!({ "type": "revenir_a_sauvegarde", "nom": faite })).is_err());
    assert_eq!(fs::read_to_string(scene.fichier()).unwrap(), recent);
}
