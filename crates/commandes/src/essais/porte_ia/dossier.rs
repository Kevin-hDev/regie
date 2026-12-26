//! Une IA crée une vidéo, y range ce qu'elle fabrique, et la fait avancer : jusqu'où, et ce qui lui est refusé.
use super::*;
use regie_formats::{Etape, Role};

fn vide() -> Porte {
    Porte::ouverte(Banc::pret())
}

fn creer(porte: &Porte, titre: &str) -> Id {
    let rendu = porte.lire(json!({ "type": "creer_video", "titre": titre }));
    assert_eq!((&rendu["fait"], &rendu["quoi"]), (&json!(true), &json!("Vidéo créée")));
    serde_json::from_value(rendu["video"].clone()).unwrap()
}

fn dossier(porte: &Porte, video: &Id) -> Value {
    porte.lire(json!({ "type": "lire_dossier", "video": video }))
}

#[test]
fn d_une_video_neuve_au_film_montre_sans_quitter_son_dossier() {
    let porte = vide();
    let video = creer(&porte, "Le pain");
    let lu = dossier(&porte, &video);
    assert_eq!(lu["places"], json!(["1 Script", "2 Images", "3 Clips", "4 Voix et sons", "5 Montage", "6 Publication"]));
    let lieu = PathBuf::from(lu["dossier"].as_str().unwrap());
    assert_eq!(lieu, dunce::canonicalize(porte.chemin("Regie/Mes vidéos/Le pain")).unwrap());

    // L'IA écrit le script par Régie, puis dépose un film elle-même.
    let fichiers = porte.lire(json!({ "type": "lire_video", "video": video }))["fichiers"].clone();
    let script = fichiers.as_array().unwrap().iter().find(|f| f["role"] == "script").unwrap()["chemin"].clone();
    let empreinte = porte.lire(json!({ "type": "lire_texte", "video": video, "chemin": script }))["empreinte"].clone();
    porte.lire(json!({ "type": "ecrire_script", "video": video, "chemin": script, "contenu": "De la farine.", "empreinte": empreinte }));
    assert_eq!(fs::read_to_string(lieu.join("1 Script/script.txt")).unwrap(), "De la farine.");
    fs::write(lieu.join("5 Montage/film.mp4"), "faux film").unwrap();
    porte.lire(json!({ "type": "montrer_version", "video": video, "chemin": "Le pain/5 Montage/film.mp4" }));
    assert_eq!(porte.fiche(&video).pieces[&Role::Regarder].chemin, "Le pain/5 Montage/film.mp4");
}

#[test]
fn annuler_la_creation_retire_la_video_et_laisse_les_fichiers() {
    let porte = vide();
    let video = creer(&porte, "Le pain");
    fs::write(porte.chemin("Regie/Mes vidéos/Le pain/2 Images/four.png"), "image").unwrap();
    porte.ok(json!({ "type": "annuler", "action": porte.historique()[0].id }));
    porte.refus(json!({ "type": "lire_dossier", "video": video }));
    assert_eq!(fs::read_to_string(porte.chemin("Regie/Mes vidéos/Le pain/2 Images/four.png")).unwrap(), "image");
}

#[test]
fn une_creation_refusee_ne_laisse_rien_sur_le_disque() {
    let porte = vide();
    let avant = fs::read_dir(porte.chemin("Regie/Mes vidéos")).unwrap().count();
    for demande in [json!({ "titre": "" }), json!({ "titre": "deux\nlignes" }), json!({ "titre": "x".repeat(5_000) }), json!({ "titre": "Le pain", "idee": "inconnue" }), json!({ "titre": "Le pain", "source": "s" })] {
        let mut demande = demande;
        demande["type"] = "creer_video".into();
        let refus = porte.refus(demande);
        assert!(!refus.contains('/'), "{refus}");
    }
    assert_eq!(fs::read_dir(porte.chemin("Regie/Mes vidéos")).unwrap().count(), avant);
    // Un titre n'est jamais un chemin.
    let video = creer(&porte, "../../ailleurs");
    let lieu = PathBuf::from(dossier(&porte, &video)["dossier"].as_str().unwrap());
    assert_eq!(lieu.parent().unwrap(), dunce::canonicalize(porte.chemin("Regie/Mes vidéos")).unwrap());
}

#[test]
fn le_dossier_ne_se_donne_que_s_il_est_a_cette_video_et_la() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    banc.poser("videos/v0/film.mp4", "film", 1);
    fs::create_dir_all(banc.chemin("videos/v0/2 Images")).unwrap();
    let porte = Porte::ouverte(banc);
    assert_eq!(dossier(&porte, &ids[0])["places"], json!(["2 Images"]), "seuls ceux qui y sont");
    fs::remove_dir_all(porte.chemin("videos")).unwrap();
    let refus = porte.refus(json!({ "type": "lire_dossier", "video": ids[0] }));
    assert!(refus.contains("Branche le disque") && !refus.contains('/'), "{refus}");
    porte.refus(json!({ "type": "lire_dossier", "video": "inconnue" }));
    let journal = fs::read_to_string(porte.chemin("ordi/journal.jsonl")).unwrap();
    assert!(journal.contains("LireDossier") && !journal.contains("2 Images"), "{journal}");
}

/// Un lien mènerait l'IA écrire hors de la vidéo.
#[cfg(unix)]
#[test]
fn un_lien_ne_passe_ni_pour_le_dossier_ni_pour_une_place() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    fs::create_dir_all(banc.chemin("ailleurs")).unwrap();
    fs::create_dir_all(banc.chemin("videos/v0")).unwrap();
    std::os::unix::fs::symlink(banc.chemin("ailleurs"), banc.chemin("videos/v0/2 Images")).unwrap();
    if banc.chemin("videos/v1").exists() {
        fs::remove_dir_all(banc.chemin("videos/v1")).unwrap();
    }
    std::os::unix::fs::symlink(banc.chemin("ailleurs"), banc.chemin("videos/v1")).unwrap();
    let porte = Porte::ouverte(banc);
    assert_eq!(dossier(&porte, &ids[0])["places"], json!([]));
    let refus = porte.refus(json!({ "type": "lire_dossier", "video": ids[1] }));
    assert!(!refus.contains("ailleurs"), "{refus}");
}

#[test]
fn une_video_d_un_seul_fichier_n_a_pas_de_dossier() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    {
        let mut etat = banc.regie.etat().unwrap();
        let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
        atelier.fiche.sources.iter_mut().for_each(|s| s.decoupe = Decoupe::Fichier);
    }
    let porte = Porte::ouverte(banc);
    assert!(porte.refus(json!({ "type": "lire_dossier", "video": id })).contains("un seul fichier"));
}

#[test]
fn une_ia_change_l_etape_de_fabrication_et_pas_celles_de_l_utilisateur() {
    let porte = vide();
    let video = creer(&porte, "Le pain");
    let aller = |etape: &str| json!({ "type": "changer_etape", "video": video, "etape": etape });
    let nom = || porte.lire(json!({ "type": "lire_video", "video": video }))["etape"].clone();
    porte.lire(aller("Finition"));
    assert_eq!(nom(), "Finition");
    assert_eq!(porte.lire(aller("Finition")), json!({ "fait": false }));
    for refusee in ["En ligne", "Abandonnée", "À trier", "Nulle part", ""] {
        assert!(porte.refus(aller(refusee)).contains("restent à l'utilisateur"), "{refusee}");
    }
    porte.ok(json!({ "type": "classer", "videos": [video], "etape": { "type": "publiee" } }));
    assert!(porte.refus(aller("Finition")).contains("que dans Régie"));
    assert_eq!(porte.fiche(&video).etape, Etape::Publiee);
}

#[test]
fn deux_etapes_du_meme_nom_celle_de_sa_liste_passe_d_abord() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let etape = |id: &str, nom: &str| json!({ "id": id, "nom": nom, "exigences": [] });
    let liste = |id: &str| json!({ "id": id, "nom": id, "etapes": [etape("a", "Script"), etape("b", "Montage")] });
    banc.ok(json!({ "type": "changer_listes", "listes": [liste("un"), liste("deux")] }));
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "en_cours", "liste": "deux", "etape": "a" } }));
    let porte = Porte::ouverte(banc);
    porte.lire(json!({ "type": "changer_etape", "video": id, "etape": "Montage" }));
    let voulue: Etape = serde_json::from_value(json!({ "type": "en_cours", "liste": "deux", "etape": "b" })).unwrap();
    assert_eq!(porte.fiche(&id).etape, voulue);
}
