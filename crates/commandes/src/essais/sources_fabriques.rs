//! Critère 8 : ce que Régie fabrique à côté d'une vidéo n'en est jamais une autre, et ne change pas ce qui se regarde.
use super::plateau::media;
use super::poser::{a, ranger};
use super::*;
use crate::pose::Pose;
use regie_formats::{Depot, EtatPose, Role};

/// Une source, déjà posée, sans FFmpeg.
fn posee(decoupe: &str, depart: &str) -> (Banc, Id) {
    let banc = Banc::avec(Programmes { ffmpeg: None, ffprobe: None });
    banc.poser(depart, media("film.mp4"), 0);
    banc.ajouter("videos", decoupe);
    ranger(&banc, "calme");
    let id = banc.videos()[0].id.clone();
    banc.regler(&id, "ajouter", a(-19.0)).unwrap();
    poser(&banc, &id);
    (banc, id)
}

fn poser(banc: &Banc, id: &Id) {
    Pose::de(&banc.regie, id.clone()).finir_avec("finale").unwrap();
}

fn etat(banc: &Banc, id: &Id) -> EtatPose {
    let Reponse::Video(detail) = banc.ok(json!({ "type": "video", "video": id })) else { unreachable!() };
    detail.musique.pose
}

#[test]
fn relire_ne_trouve_aucune_video_de_plus() {
    for (decoupe, depart) in [("dossier", "videos/a/film.mp4"), ("fichier", "videos/film.mp4")] {
        let (banc, id) = posee(decoupe, depart);
        let avant = banc.fiche(&id);
        let bilan = banc.relire();
        assert_eq!((bilan.ajoutees, bilan.introuvables, banc.videos().len()), (0, 0, 1), "{decoupe}");
        assert_eq!((banc.fiche(&id).pieces, etat(&banc, &id)), (avant.pieces.clone(), EtatPose::AJour));
        // Un export à lui arrive : il peut devenir la vidéo à regarder, mais ne prend pas le rôle du fichier fabriqué.
        if decoupe == "dossier" {
            banc.poser("videos/a/film export final.mp4", "à lui", 0);
            banc.relire();
            assert_eq!(banc.fiche(&id).pieces[&Role::Finale], avant.pieces[&Role::Finale]);
            fs::remove_file(banc.chemin("videos/a/film export final.mp4")).unwrap();
        }
        // Rendre à Régie le choix de la vidéo à regarder ne lui fait pas prendre celle qui porte déjà la musique.
        let finale = avant.pieces[&Role::Finale].chemin.clone();
        banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": finale }));
        banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": null }));
        if decoupe == "dossier" {
            assert_eq!(banc.fiche(&id).pieces[&Role::Regarder].chemin, "a/film.mp4");
        }
    }
}

#[test]
fn sans_role_le_fichier_reste_connu() {
    let (banc, id) = posee("fichier", "videos/film.mp4");
    banc.poser("videos/la mienne.mp4", "à moi", 0);
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "la mienne.mp4" }));
    assert_eq!((banc.relire().ajoutees, banc.videos().len()), (0, 1));
    let lieu = banc.autoriser("videos/film-finale.mp4");
    let Reponse::ExaminerDepot(depots) = banc.ok(json!({ "type": "examiner_depot", "lieux": [lieu] })) else { unreachable!() };
    assert!(matches!(&depots[..], [Depot::Connu { video: Some(v), .. }] if *v == id), "{depots:?}");
    // Retirée, la vidéo ne revient pas par ce qu'elle a laissé derrière elle.
    banc.ok(json!({ "type": "retirer_videos", "videos": [id] }));
    assert_eq!((banc.relire().ajoutees, banc.videos().len()), (0, 0));
}

#[test]
fn un_dossier_renomme_garde_sa_pose() {
    for (decoupe, depart) in [("dossier", "videos/a/film.mp4"), ("fichier", "videos/a/film.mp4")] {
        let (banc, id) = posee(decoupe, depart);
        super::fabrique::vieillir(&banc.chemin("videos/a/film-finale.mp4"), 0);
        banc.relire();
        fs::rename(banc.chemin("videos/a"), banc.chemin("videos/b")).unwrap();
        let bilan = banc.relire();
        assert_eq!((bilan.ajoutees, bilan.introuvables, etat(&banc, &id)), (0, 0, EtatPose::AJour), "{decoupe}");
        let fabrique = banc.fiche(&id).fabriques.remove(&Role::Finale).unwrap();
        assert_eq!((fabrique.chemin.as_str(), fabrique.depart.as_deref()), ("b/film-finale.mp4", Some("b/film.mp4")));
    }
}

#[test]
fn deplacee_ou_effacee_elle_est_perdue_sans_erreur() {
    for ailleurs in [Some("videos/a/exports"), None] {
        let (banc, id) = posee("dossier", "videos/a/film.mp4");
        let finale = banc.chemin("videos/a/film-finale.mp4");
        super::fabrique::vieillir(&finale, 0);
        banc.relire();
        match ailleurs {
            Some(dossier) => {
                fs::create_dir(banc.chemin(dossier)).unwrap();
                fs::rename(&finale, banc.chemin(dossier).join("film-finale.mp4")).unwrap();
            }
            None => fs::remove_file(&finale).unwrap(),
        }
        assert_eq!(etat(&banc, &id), EtatPose::Perdue);
        assert_eq!((banc.relire().ajoutees, banc.videos().len(), etat(&banc, &id)), (0, 1, EtatPose::Perdue));
        poser(&banc, &id);
        assert_eq!((etat(&banc, &id), banc.relire().ajoutees), (EtatPose::AJour, 0));
    }
}
