//! La place de Régie : dans un projet qui existe déjà, puis ailleurs. Ce qu'elle contient suit, ce qu'elle suit reste où il est.
use super::creer_video::creer;
#[cfg(unix)]
use super::plateau::*;
use super::*;
use crate::ecriture::coupure;
use regie_formats::{CodeErreur, Evenement, Role};

fn choisir(banc: &Banc, dossier: &str) -> Result<Reponse, Erreur> {
    let lieu = banc.autoriser(dossier);
    banc.agir(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" }))
}

fn deplacer(banc: &Banc, vers: &str) -> Result<Reponse, Erreur> {
    let lieu = banc.autoriser(vers);
    banc.agir(json!({ "type": "deplacer_atelier", "lieu": lieu }))
}

fn lieu(banc: &Banc) -> PathBuf {
    banc.demarrage().atelier.unwrap().lieu.into()
}

/// Son script se lit : Régie sait où sont ses fichiers.
fn suivie(banc: &Banc, video: &Id) -> bool {
    let Reponse::Video(vue) = banc.ok(json!({ "type": "video", "video": video })) else { unreachable!() };
    let chemin = &vue.fiche.pieces[&Role::Script].chemin;
    banc.agir(json!({ "type": "lire_texte", "video": video, "chemin": chemin })).is_ok()
}

#[test]
fn dans_un_projet_elle_se_fait_une_place_a_part() {
    let banc = Banc::nu();
    fs::create_dir_all(banc.chemin("projet/rushs")).unwrap();
    fs::write(banc.chemin("projet/notes.txt"), "à moi").unwrap();
    choisir(&banc, "projet").unwrap();
    assert_eq!(lieu(&banc), banc.chemin("projet/Régie"));
    let mut dedans: Vec<_> = fs::read_dir(banc.chemin("projet")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    dedans.sort();
    assert_eq!(dedans, ["Régie", "notes.txt", "rushs"]);
    // Désigné une seconde fois, le projet mène au même atelier, avec ce qu'il contient.
    let video = creer(&banc, "Le lac");
    choisir(&banc, "projet").unwrap();
    assert!(suivie(&banc, &video));
}

#[test]
fn dans_un_projet_deja_suivi_ses_videos_ne_sont_pas_comptees_deux_fois() {
    let banc = Banc::nu();
    fs::create_dir_all(banc.chemin("projet/lac")).unwrap();
    fs::write(banc.chemin("projet/lac/film.mp4"), "x").unwrap();
    choisir(&banc, "projet").unwrap();
    creer(&banc, "La mer");
    banc.ajouter("projet", "dossier");
    let mut titres: Vec<_> = banc.videos().into_iter().map(|v| v.titre).collect();
    titres.sort();
    assert_eq!(titres, ["La mer", "lac"]);
}

#[test]
fn deplacee_elle_emporte_ses_videos_et_rien_d_autre() {
    let mut banc = Banc::pret();
    let video = creer(&banc, "Le lac");
    fs::create_dir(banc.chemin("projet")).unwrap();
    let recu = banc.ecouter();
    deplacer(&banc, "projet").unwrap();
    let annonces: Vec<_> = recu.try_iter().collect();
    assert!(annonces.contains(&Evenement::Atelier) && annonces.contains(&Evenement::Videos { videos: None }), "{annonces:?}");
    assert_eq!(lieu(&banc), banc.chemin("projet/Regie"));
    assert!(!banc.chemin("Regie").exists() && banc.chemin("videos").is_dir());
    assert!(suivie(&banc, &video));
    // « Mes vidéos » reste la même source : la suivante y va, au nouvel endroit.
    let suivante = creer(&banc, "La mer");
    assert!(banc.chemin("projet/Regie/Mes vidéos/La mer").is_dir());
    banc.relancer();
    assert!(suivie(&banc, &video) && suivie(&banc, &suivante) && banc.demarrage().atelier_perdu.is_none());
    assert_eq!(banc.demarrage().atelier.unwrap().fiche.sources.len(), 2);
    // L'ancien endroit reste permis jusqu'à la fermeture ; après, il se désigne.
    deplacer(&banc, "").unwrap();
    assert_eq!(lieu(&banc), banc.chemin("Regie"));
    assert!(suivie(&banc, &video));
}

#[test]
fn y_revenir_ne_demande_pas_de_redesigner_l_ancien_endroit() {
    let banc = Banc::pret();
    fs::create_dir(banc.chemin("projet")).unwrap();
    deplacer(&banc, "projet").unwrap();
    let ancien = banc.chemin("Regie");
    banc.ok(json!({ "type": "deplacer_atelier", "lieu": ancien.parent() }));
    assert_eq!(lieu(&banc), banc.chemin("Regie"));
}

#[test]
fn un_mauvais_endroit_est_refuse_et_rien_ne_bouge() {
    let banc = Banc::pret();
    let video = creer(&banc, "Le lac");
    fs::create_dir_all(banc.chemin("pris/Regie")).unwrap();
    for vers in ["", "Regie", "Regie/Mes vidéos", "ordi", "pris"] {
        assert_eq!(code(deplacer(&banc, vers)), CodeErreur::DemandeInvalide, "{vers}");
        assert!(lieu(&banc) == banc.chemin("Regie") && suivie(&banc, &video), "{vers}");
    }
    assert_eq!(code(banc.agir(json!({ "type": "deplacer_atelier", "lieu": banc.chemin("videos") }))), CodeErreur::HorsLimites);
    assert_eq!(fs::read_dir(banc.chemin("pris/Regie")).unwrap().count(), 0);
    assert_eq!(code(choisir(&banc, "ordi")), CodeErreur::DemandeInvalide);
    assert!(!banc.chemin("ordi/Régie").exists());
}

#[test]
fn dans_l_exemple_elle_ne_se_deplace_pas() {
    let banc = Banc::pret();
    banc.essayer().unwrap();
    assert_eq!(code(deplacer(&banc, "videos")), CodeErreur::DemandeInvalide);
    banc.quitter();
    assert_eq!(lieu(&banc), banc.chemin("Regie"));
}

/// Un programme qui écrit dans le dossier le perdrait en route.
#[test]
#[cfg(unix)]
fn pendant_un_travail_elle_attend() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, numero) = ffmpeg_sans_fin(outils.path());
    let banc = Banc::avec(programmes);
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.poser("clips/lac/couverture.jpg", media("couverture.jpg"), 1);
    banc.ajouter("clips", "dossier");
    let travail = banc.preparer("lac", "lac/film.mp4").unwrap();
    super::fabrique::attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    fs::create_dir(banc.chemin("projet")).unwrap();
    assert_eq!(code(deplacer(&banc, "projet")), CodeErreur::Occupe);
    banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
    banc.fin(&travail.id);
    deplacer(&banc, "projet").unwrap();
}

/// Coupée n'importe où, elle est à l'un des deux endroits, entière, et ses vidéos avec.
#[test]
fn coupee_en_route_elle_se_retrouve_avec_ses_videos() {
    let mut perdus = 0;
    for pas in 0..50 {
        let mut banc = Banc::pret();
        let video = creer(&banc, "Le lac");
        fs::create_dir(banc.chemin("projet")).unwrap();
        let vers = banc.autoriser("projet");
        coupure::apres(Some(pas));
        let rendu = banc.agir(json!({ "type": "deplacer_atelier", "lieu": vers }));
        coupure::apres(None);
        banc.relancer();
        if banc.demarrage().atelier_perdu.is_some() {
            perdus += 1;
            let lieu = banc.autoriser("projet/Regie");
            banc.ok(json!({ "type": "retrouver_atelier", "lieu": lieu }));
        }
        assert!(suivie(&banc, &video), "pas {pas}");
        if rendu.is_ok() {
            assert_eq!(lieu(&banc), banc.chemin("projet/Regie"));
            assert!(pas > 1);
            return;
        }
    }
    unreachable!("jamais finie : {perdus}");
}

/// Déplacé à la main dans le Finder, puis désigné : « Mes vidéos » est cherché au nouvel endroit.
#[test]
fn deplacee_a_la_main_puis_retrouvee_ses_videos_suivent() {
    let mut banc = Banc::pret();
    let video = creer(&banc, "Le lac");
    banc.regie.fermer();
    fs::rename(banc.chemin("Regie"), banc.chemin("ailleurs")).unwrap();
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    let lieu = banc.autoriser("ailleurs");
    banc.ok(json!({ "type": "retrouver_atelier", "lieu": lieu }));
    assert!(suivie(&banc, &video));
    creer(&banc, "La mer");
    assert!(banc.chemin("ailleurs/Mes vidéos/La mer").is_dir());
    assert_eq!(banc.demarrage().atelier.unwrap().fiche.sources.len(), 2);
}

/// Son disque débranché, on en a pris un autre entre-temps : le premier retrouve ses vidéos, pas celles du second.
#[test]
fn un_ancien_dossier_retrouve_a_encore_ses_videos() {
    let mut banc = Banc::pret();
    let video = creer(&banc, "Le lac");
    banc.regie.fermer();
    fs::rename(banc.chemin("Regie"), banc.chemin("debranche")).unwrap();
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    fs::create_dir(banc.chemin("neuf")).unwrap();
    choisir(&banc, "neuf").unwrap();
    fs::rename(banc.chemin("debranche"), banc.chemin("Regie")).unwrap();
    let lieu = banc.autoriser("Regie");
    banc.ok(json!({ "type": "retrouver_atelier", "lieu": lieu }));
    assert!(suivie(&banc, &video));
}

/// Un dossier reçu peut porter un lien à la place d'un dossier de vidéos : ce qu'il y a au bout n'est à aucune vidéo.
#[cfg(unix)]
#[test]
fn un_lien_a_la_place_d_un_dossier_de_videos_ne_mene_nulle_part() {
    use std::os::unix::fs::symlink;
    let mut banc = Banc::pret();
    banc.poser_source("dedans", "Regie/Rushs");
    banc.poser("perso/journal.txt", "à moi", 1);
    let dedans = Id::try_from("dedans".to_owned()).unwrap();
    let mene = |banc: &Banc| banc.regie.etat().unwrap().sources().racine(&dedans).map_err(|e| e.code);
    assert_eq!(mene(&banc), Ok(banc.chemin("Regie/Rushs")));
    // Posé pendant que Régie est ouverte, par un dossier partagé.
    fs::remove_dir(banc.chemin("Regie/Rushs")).unwrap();
    symlink(banc.chemin("perso"), banc.chemin("Regie/Rushs")).unwrap();
    assert_eq!(mene(&banc), Err(CodeErreur::SourceAbsente));
    // Et dans un dossier retrouvé ailleurs.
    banc.regie.fermer();
    fs::rename(banc.chemin("Regie"), banc.chemin("recu")).unwrap();
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    let lieu = banc.autoriser("recu");
    banc.ok(json!({ "type": "retrouver_atelier", "lieu": lieu }));
    assert_eq!(mene(&banc), Err(CodeErreur::SourceAbsente));
    let note = banc.regie.etat().unwrap().reglages.sources[&dedans].clone();
    assert_eq!(Path::new(&note), banc.chemin("Regie/Rushs"));
}
