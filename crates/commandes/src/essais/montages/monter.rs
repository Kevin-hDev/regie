//! « Monter » : avec le vrai FFprobe, sur de vrais petits films.
use super::*;
#[cfg(unix)]
use crate::essais::fabrique::attendre;
use crate::essais::historique::{actions, basculer, dernier};
use crate::essais::musique::{piste, retirer};
use crate::essais::plateau::{media, programmes};
#[cfg(unix)]
use crate::essais::plateau::{script, FFPROBE};
use crate::essais::poser::regle;
use regie_formats::{ChoixMusique, CodeErreur, Fait, Fond, Proportions, Volume};

fn monter(banc: &Banc, id: &Id) -> Result<Fait, Erreur> {
    match banc.agir(json!({ "type": "monter", "video": id }))? {
        Reponse::Monter(fait) => Ok(fait),
        autre => unreachable!("{autre:?}"),
    }
}

/// La vidéo « film », faite de ce média.
pub(super) fn film(nom: &str) -> (Banc, Id) {
    let banc = Banc::avec(programmes());
    banc.poser("videos/film/film.mp4", media(nom), 0);
    banc.ajouter("videos", "dossier");
    let id = banc.fiches()["film"].id.clone();
    (banc, id)
}

/// Le même élément qu'à l'ajout d'un vrai son : la fabrique des essais, elle, ne mesure rien.
fn mesurer(banc: &Banc, son: &str) {
    changer_l_element(banc, son, |e| e.mesures = Some(mesures(1.0))).unwrap();
}

#[test]
fn le_film_d_avant_la_musique_devient_le_premier_plan_et_ses_pistes_passent_dans_le_montage() {
    let (banc, id) = regle(programmes());
    mesurer(&banc, "calme");
    banc.poser_la_musique(&id);
    let (avant, videos) = (banc.fiche(&id), banc.photo("videos"));
    assert!(monter(&banc, &id).unwrap().action.is_some());
    let montage = vu(&banc, &id).montage;
    let OrigineMedia::Fichier { chemin, repere, .. } = &montage.medias[0].origine else { unreachable!() };
    assert_eq!((chemin.as_str(), repere), ("film/film.mp4", &crate::reperes::repere(&banc.chemin("videos/film/film.mp4")).unwrap()));
    assert_eq!((montage.format.proportions, montage.format.images_par_s, montage.format.fond), (Proportions::Horizontal, 25, Fond::Noir));
    let plan = &montage.plans[0];
    assert_eq!((montage.plans.len(), &plan.media, plan.debut_s, plan.duree_s, &plan.volume, plan.muet, plan.compte_comme_voix), (1, &montage.medias[0].id, 0.0, 2.0, &Volume::Constant(0.0), false, true));
    assert_eq!((montage.pistes.len(), montage.pistes[0].sorte, &montage.pistes[0].parties), (1, Rayon::Musique, &avant.musique.pistes[0].parties));
    let fiche = banc.fiche(&id);
    assert_eq!((fiche.musique.choix, fiche.musique.pistes.len(), fiche.pieces), (ChoixMusique::AChoisir, 0, avant.pieces.clone()));
    assert_eq!((banc.photo("videos"), actions(&banc, Some(&id))[0].quoi.as_str()), (videos, "Montage créé"));

    // Déjà là : rien de plus.
    assert_eq!(monter(&banc, &id).unwrap(), Fait { action: None });
    basculer(&banc, "annuler");
    assert_eq!((banc.fiche(&id).musique, fichier(&banc, &id).exists(), lire(&banc, &id)), (avant.musique, false, MontageLu::Aucun {}));
    basculer(&banc, "retablir");
    assert_eq!((nu(vu(&banc, &id).montage), banc.fiche(&id).musique.pistes.len()), (nu(montage), 0));
}

/// Deux pistes, dont une de bruitages : chacune garde sa place et son réglage, rangée avec celles de sa sorte.
#[test]
fn chaque_piste_reste_la_sienne_et_va_avec_sa_sorte() {
    let (banc, id) = film("film.mp4");
    ranger_un_son(&banc, "air", Rayon::Musique, 60.0);
    ranger_un_son(&banc, "pas", Rayon::Bruitage, 1.0);
    ranger_un_son(&banc, "notes", Rayon::Voix, 3.0);
    let pistes = json!([
        avec(piste("bruits", vec![avec(partie("x", "pas"), json!({ "debut_s": 0.51 }))]), json!({ "coupee": true })),
        piste("mixte", vec![partie("y", "air"), avec(partie("z", "notes"), json!({ "debut_s": 1.0 }))]),
        piste("rapide", vec![avec(partie("w", "notes"), json!({ "vitesse": 1.1 }))]),
        piste("dite", vec![partie("v", "notes")]),
    ]);
    banc.regler(&id, "ajouter", pistes).unwrap();
    monter(&banc, &id).unwrap();
    let montage = vu(&banc, &id).montage;
    let rangees: Vec<_> = montage.pistes.iter().map(|p| (p.id.as_str(), p.sorte, p.coupee)).collect();
    assert_eq!(rangees, [("dite", Rayon::Voix, false), ("mixte", Rayon::Musique, false), ("rapide", Rayon::Musique, false), ("bruits", Rayon::Bruitage, true)]);
    // Calé sur une image, à 25 par seconde.
    assert_eq!((montage.pistes[3].parties[0].debut_s, montage.medias.len()), (0.52, 4));
}

#[test]
fn le_format_suit_l_image_telle_qu_on_la_voit() {
    let (banc, id) = film("debout.mp4");
    monter(&banc, &id).unwrap();
    let montage = vu(&banc, &id).montage;
    assert_eq!((montage.format.proportions, montage.medias[0].mesures.largeur, montage.medias[0].mesures.hauteur), (Proportions::Vertical, Some(180), Some(320)));
    assert!(vu(&banc, &id).medias.values().all(|m| m.fichier == regie_formats::EtatFichier::Present));
}

/// Un choix qui n'est pas « ici » ne se défait pas : la musique est déjà dans le film, ou refusée.
#[test]
fn une_musique_que_regie_ne_pose_pas_reste_dans_la_fiche() {
    let (banc, id) = film("film.mp4");
    ranger_un_son(&banc, "air", Rayon::Musique, 60.0);
    banc.regler(&id, "ajouter", json!([piste("p", vec![partie("a", "air")])])).unwrap();
    banc.decider(&id, "deja_dedans", &["air"]).unwrap();
    let avant = banc.fiche(&id);
    monter(&banc, &id).unwrap();
    assert_eq!((banc.fiche(&id), vu(&banc, &id).montage.pistes.len()), (avant, 0));
}

#[test]
fn sans_film_le_montage_est_vide_et_ce_qui_manque_se_dit() {
    let banc = Banc::sans_source();
    let id = crate::essais::creer_video::creer(&banc, "Les semis");
    monter(&banc, &id).unwrap();
    let montage = vu(&banc, &id).montage;
    assert_eq!((montage.plans.len(), montage.medias.len(), montage.format.proportions, dernier(&banc).quoi.as_str()), (0, 0, Proportions::Vertical, "Montage créé"));

    let refuse = |banc: &Banc, id: &Id, code: CodeErreur, phrase: &str| {
        let avant = banc.photo("Regie");
        let refus = monter(banc, id).unwrap_err();
        assert_eq!((refus.code, refus.message.as_str(), banc.photo("Regie")), (code, phrase, avant));
    };
    let (banc, id) = film("film.mp4");
    ranger_un_son(&banc, "air", Rayon::Musique, 60.0);
    banc.regler(&id, "ajouter", json!([piste("p", vec![partie("a", "air")])])).unwrap();
    retirer(&banc, "air");
    refuse(&banc, &id, CodeErreur::Introuvable, "Ce morceau n'est plus dans la bibliothèque. Ajoute-le de nouveau, puis recommence.");
    fs::write(banc.chemin("videos/film/film.mp4"), "abîmé").unwrap();
    refuse(&banc, &id, CodeErreur::FichierIllisible, "Ce fichier ne se lit pas : il est abîmé, ou pas fini d'écrire.");
    fs::write(banc.chemin("videos/film/film.mp4"), media("son.m4a")).unwrap();
    refuse(&banc, &id, CodeErreur::DemandeInvalide, "Ce fichier n'a pas d'image. Désigne d'abord la vidéo à regarder.");
    fs::remove_file(banc.chemin("videos/film/film.mp4")).unwrap();
    assert_eq!(code(banc.agir(json!({ "type": "monter", "video": id }))), CodeErreur::Introuvable);
    assert!(!fichier(&banc, &id).exists());
}

/// Mesurer prend du temps, et rien n'attend pendant : la vidéo a pu partir, changer, ou être montée d'ailleurs.
#[cfg(unix)]
#[test]
fn ce_qui_change_pendant_la_mesure_n_est_pas_recouvert() {
    let pendant = |geste: &dyn Fn(&Banc, &Id)| {
        let faux = tempfile::tempdir().unwrap();
        let (bloque, commence) = (faux.path().join("bloque"), faux.path().join("commence"));
        let lignes = format!("echo > '{}'\nwhile [ -e '{}' ]; do sleep 0.02; done\nexec {FFPROBE} \"$@\"", commence.display(), bloque.display());
        let banc = Banc::avec(crate::Programmes { ffprobe: Some(script(&faux.path().join("ffprobe"), &lignes)), ..Default::default() });
        banc.poser("videos/film/film.mp4", media("film.mp4"), 0);
        banc.poser("videos/film/autre.mp4", media("debout.mp4"), 1);
        banc.ajouter("videos", "dossier");
        let id = banc.fiches()["film"].id.clone();
        banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": "film/film.mp4" }));
        fs::write(&bloque, "").unwrap();
        drop(fs::remove_file(&commence));
        let rendu = std::thread::scope(|fils| {
            let monte = fils.spawn(|| monter(&banc, &id));
            attendre("la mesure", || commence.exists().then_some(()));
            geste(&banc, &id);
            fs::remove_file(&bloque).unwrap();
            monte.join().unwrap()
        });
        let montage = fs::read(fichier(&banc, &id)).ok();
        (rendu.map_err(|e| e.code), montage)
    };
    assert!(matches!(pendant(&|_, _| {}), (Ok(Fait { action: Some(_) }), Some(_))));
    let retirer = |banc: &Banc, id: &Id| drop(banc.ok(json!({ "type": "retirer_videos", "videos": [id] })));
    assert_eq!(pendant(&retirer), (Err(CodeErreur::Introuvable), None));
    let designer = |banc: &Banc, id: &Id| drop(banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": "film/autre.mp4" })));
    assert_eq!(pendant(&designer), (Err(CodeErreur::ChangeAilleurs), None));
    let ailleurs = |banc: &Banc, id: &Id| {
        fs::create_dir_all(fichier(banc, id).parent().unwrap()).unwrap();
        fs::write(fichier(banc, id), serde_json::to_vec(&crate::montages::vide(id.clone())).unwrap()).unwrap();
    };
    let (rendu, montage) = pendant(&ailleurs);
    assert_eq!((rendu, serde_json::from_slice::<Montage>(&montage.unwrap()).unwrap().plans.len()), (Ok(Fait { action: None }), 0));
}
