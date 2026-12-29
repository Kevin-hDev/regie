//! Le ménage, la bibliothèque, les étapes, la musique, la version finale et les sauvegardes connaissent les montages.
use super::*;
use crate::essais::menage::{contenu, poser};
use crate::essais::menage_jeter::{banc as banc_qui_jette, jeter, refuse};
use crate::essais::plateau::{media, programmes};
use crate::essais::poser::{a, regle, FINALE};
use crate::fabriques::fraicheur::reglages_du_montage;
use crate::pose::Pose;
use regie_formats::{CodeErreur, EtatPose, Exigence, Fabrique, Role, VERSION_MONTAGE};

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
    let phrase = "Régie ne peut pas lire en entier le montage de « Vidéo 0 », et ne sait pas s'il se sert de ce fichier. Ouvre ce montage pour voir quoi faire.";
    let fichier = super::fichier(&banc, &id);
    let entier = fs::read_to_string(&fichier).unwrap();
    for abime in [entier[..entier.len() / 2].to_owned(), entier.replacen(&format!("\"version\":{VERSION_MONTAGE}"), "\"version\":99", 1)] {
        fs::write(&fichier, abime).unwrap();
        assert_eq!(jeter(&banc, &["a.mp4"]).unwrap_err().message, phrase);
        assert!(banc.photo("corbeille").is_empty());
    }
    fs::write(&fichier, entier).unwrap();
    // Celui d'une vidéo retirée ne protège rien, lisible ou non.
    fs::write(fichier.with_file_name("retiree.json"), "{").unwrap();
    assert_eq!(jeter(&banc, &["a.mp4"]).unwrap().nombre, 1);
}

/// La version finale d'une vidéo peut servir de plan dans le montage d'une autre : la refaire changerait cette autre vidéo.
#[test]
fn poser_une_musique_ne_remplace_pas_une_version_que_lit_un_montage() {
    for (abime, retiree) in [(false, false), (true, false), (true, true)] {
        let (mut banc, id) = regle(Programmes::default());
        let autre = banc.poser_fiches(1).remove(0);
        Pose::de(&banc.regie, id.clone()).finir_avec("ancienne").unwrap();
        super::connus::monter(&banc, &autre, "videos", &["film/film-finale.mp4"]);
        if abime {
            let fichier = super::fichier(&banc, &autre);
            if retiree {
                fs::rename(&fichier, fichier.with_file_name("retiree.json")).unwrap();
            }
            fs::write(if retiree { fichier.with_file_name("retiree.json") } else { fichier }, "{").unwrap();
            banc.relancer();
        }
        banc.regler(&id, "volume", a(-12.0)).unwrap();
        Pose::de(&banc.regie, id.clone()).finir_avec("neuve").unwrap();
        let lu = |chemin: &str| fs::read_to_string(banc.chemin(chemin)).unwrap_or_default();
        let attendu = if retiree { ("neuve", "") } else { ("ancienne", "neuve") };
        assert_eq!((lu(FINALE), lu("videos/film/film-finale-2.mp4")), (attendu.0.into(), attendu.1.into()), "abîmé : {abime}, retirée : {retiree}");
    }
}

/// Une couverture aussi : elle peut servir d'image.
#[test]
fn une_couverture_neuve_ne_remplace_pas_celle_que_lit_un_montage() {
    let banc = Banc::avec(programmes());
    banc.poser("videos/film/film.mp4", media("film.mp4"), 0);
    banc.ajouter("videos", "dossier");
    let id = banc.fiches()["film"].id.clone();
    let couvrir = |instant_s: f64| banc.ok(json!({ "type": "fabriquer_couverture", "video": id, "depart": { "type": "instant", "instant_s": instant_s } }));
    couvrir(0.0);
    let premiere = fs::read(banc.chemin("videos/film/film-couverture.jpg")).unwrap();
    super::connus::monter(&banc, &banc.poser_fiches(1)[0], "videos", &["film/film-couverture.jpg"]);
    couvrir(1.0);
    assert_eq!(fs::read(banc.chemin("videos/film/film-couverture.jpg")).unwrap(), premiere);
    assert_eq!(banc.fiche(&id).pieces[&Role::Couverture].chemin, "film/film-couverture-2.jpg");
    // Annuler rend la première à la vidéo, sans toucher à son fichier.
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(banc.fiche(&id).pieces[&Role::Couverture].chemin, "film/film-couverture.jpg");
    assert_eq!(fs::read(banc.chemin("videos/film/film-couverture.jpg")).unwrap(), premiere);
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
        let finale = Fabrique { chemin: "finale.mp4".into(), empreintes: Vec::new(), sous_titres: Vec::new(), depart: None, reglages: reglages_du_montage(&trace), element: None, le: maintenant() };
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
    let recent = fs::read_to_string(scene.fichier()).unwrap().replacen(&format!("\"version\":{VERSION_MONTAGE}"), "\"version\":99", 1);
    fs::write(scene.fichier(), &recent).unwrap();
    assert!(banc.agir(json!({ "type": "revenir_a_sauvegarde", "nom": faite })).is_err());
    assert_eq!(fs::read_to_string(scene.fichier()).unwrap(), recent);
}
