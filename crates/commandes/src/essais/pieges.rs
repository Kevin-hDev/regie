//! Un atelier reçu de quelqu'un d'autre : rien n'est lu, écrit ni effacé hors de lui, et rien n'y fige l'appli.
use super::fabrique::{sans_figer, tube};
use super::*;
use regie_formats::{CodeErreur, Demarrage};
use std::os::unix::fs::{symlink, PermissionsExt};

fn pret() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/s.txt"), "avant").unwrap();
    (banc, id)
}

/// Le vrai morceau part dehors, avec ce que l'utilisateur y a déjà ; un lien prend sa place.
fn detourner(banc: &Banc, morceau: &str, deja_la: impl Fn(usize) -> String) {
    let (place, dehors) = (banc.chemin("Regie").join(morceau), banc.chemin("dehors"));
    if place.exists() {
        fs::rename(&place, &dehors).unwrap();
    } else {
        fs::create_dir_all(place.parent().unwrap()).unwrap();
        fs::create_dir(&dehors).unwrap();
    }
    if dehors.is_dir() {
        (0..150).for_each(|i| fs::write(dehors.join(deja_la(i)), "à moi").unwrap());
    }
    symlink(&dehors, place).unwrap();
}

fn rouvrir(banc: &mut Banc) -> Result<Reponse, Erreur> {
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    banc.agir(json!({ "type": "demarrage" }))
}

fn renommer(banc: &Banc, id: &Id) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "renommer", "video": id, "titre": "Neuf" }))
}

fn versions(id: &Id) -> String {
    format!("textes/{id}/{}", &crate::reperes::empreinte(b"v0/s.txt")[..32])
}

#[test]
fn un_atelier_dont_un_morceau_est_un_lien_ne_s_ouvre_pas() {
    for morceau in ["Données de Régie", "Données de Régie/atelier.json", "Données de Régie/.verrou", "Données de Régie/fiches", "Données de Régie/historique", "Données de Régie/textes", "Mes vidéos"] {
        let (mut banc, _) = pret();
        banc.regie.fermer();
        detourner(&banc, morceau, |i| format!("IMG_{i:04}.jpg"));
        let avant = banc.photo("dehors");
        let refus = rouvrir(&mut banc).map(|_| morceau).unwrap_err();
        assert_eq!(refus.code, CodeErreur::HorsLimites, "{morceau}");
        assert!(!refus.message.contains(['/', '\\']) && refus.message.contains("sauvegarde"), "{refus}");
        assert_eq!(banc.photo("dehors"), avant, "{morceau}");
        // Remis en place, l'atelier s'ouvre comme avant.
        fs::remove_file(banc.chemin("Regie").join(morceau)).unwrap();
        fs::rename(banc.chemin("dehors"), banc.chemin("Regie").join(morceau)).unwrap();
        rouvrir(&mut banc).unwrap();
    }
}

#[test]
fn un_morceau_ne_se_nomme_jamais_par_un_chemin_qui_sort() {
    let (banc, _) = pret();
    for faux in ["", "..", "../dehors.json", "fiches/../../dehors.json", "/dehors.json", "fiches/\0.json"] {
        assert_eq!(crate::chemins::morceau(&banc.chemin("Regie/Données de Régie"), faux, crate::chemins::Sorte::Fichier).unwrap_err().code, CodeErreur::HorsLimites, "{faux:?}");
    }
}

#[test]
fn un_verrou_en_lien_ne_cree_rien_hors_de_l_atelier() {
    let (mut banc, _) = pret();
    banc.regie.fermer();
    fs::remove_file(banc.chemin("Regie/Données de Régie/.verrou")).unwrap();
    symlink(banc.chemin("cree"), banc.chemin("Regie/Données de Régie/.verrou")).unwrap();
    assert_eq!(code(rouvrir(&mut banc)), CodeErreur::HorsLimites);
    // Un dossier qui ne contient que ce piège passe pour vide : on y créerait un atelier.
    fs::create_dir(banc.chemin("vide")).unwrap();
    fs::create_dir(banc.chemin("vide/Données de Régie")).unwrap();
    symlink(banc.chemin("cree"), banc.chemin("vide/Données de Régie/.verrou")).unwrap();
    let lieu = banc.autoriser("vide");
    assert_eq!(code(banc.agir(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }))), CodeErreur::HorsLimites);
    assert!(!banc.chemin("cree").exists());
}

#[test]
fn un_verrou_qui_est_un_tube_ne_fige_pas_l_ouverture() {
    let (mut banc, _) = pret();
    banc.regie.fermer();
    let piege = banc.chemin("Regie/Données de Régie/.verrou");
    fs::remove_file(&piege).unwrap();
    tube(&piege);
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    assert_eq!(code(sans_figer(&banc, json!({ "type": "demarrage" }), &piege)), CodeErreur::HorsLimites);
}

/// Refusée au milieu, alors qu'elle est déjà notée, une création se finira : son fichier doit l'attendre.
#[test]
fn une_creation_refusee_en_chemin_garde_le_fichier_que_sa_fiche_designera() {
    let (mut banc, id) = pret();
    let proteger = |droits: u32| fs::set_permissions(banc.chemin("Regie/Données de Régie/historique"), fs::Permissions::from_mode(droits)).unwrap();
    // Notée, la fiche écrite, puis l'historique ne se laisse pas compléter.
    proteger(0o555);
    let creer = json!({ "type": "creer_texte", "video": id, "nom": "notes", "role": "script" });
    let refus = banc.agir(creer);
    proteger(0o755);
    assert_eq!(code(refus), CodeErreur::Disque);
    banc.relancer();
    assert_eq!(banc.fiche(&id).pieces[&regie_formats::Role::Script].chemin, "v0/notes.txt");
    assert!(banc.chemin("videos/v0/notes.txt").is_file());
}

fn creer_video(banc: &Banc, source: Option<&str>) -> Result<Reponse, Erreur> {
    let liste = banc.regie.etat().unwrap().atelier(&banc.regie.lieux.donnees).unwrap().fiche.listes[0].id.clone();
    banc.agir(json!({ "type": "creer_video", "titre": "Le lac", "liste": liste, "idee": null, "accroche": null, "source": source }))
}

/// Refusée avant d'être notée, une vidéo ne laisse pas un dossier qui ferait appeler la suivante « Le lac 2 ».
#[test]
fn une_video_refusee_ne_laisse_pas_son_dossier() {
    let (banc, _) = pret();
    let proteger = |droits: u32| fs::set_permissions(banc.chemin("ordi"), fs::Permissions::from_mode(droits)).unwrap();
    let avant = (banc.photo("Regie"), banc.photo("videos"));
    proteger(0o555);
    let refus = creer_video(&banc, Some("s"));
    proteger(0o755);
    assert_eq!(code(refus), CodeErreur::Disque);
    assert_eq!((banc.photo("Regie"), banc.photo("videos"), banc.chemin("videos/Vidéos de Régie").exists()), (avant.0, avant.1, false));
    creer_video(&banc, Some("s")).unwrap();
    assert!(banc.chemin("videos/Vidéos de Régie/Le lac/script.txt").is_file());
}

#[test]
fn un_lien_a_la_place_de_mes_videos_ne_recoit_aucune_video() {
    let (banc, _) = pret();
    detourner(&banc, "Mes vidéos", |i| format!("IMG_{i:04}.jpg"));
    let avant = banc.photo("dehors");
    assert_eq!(code(creer_video(&banc, None)), CodeErreur::HorsLimites);
    assert_eq!((banc.photo("dehors"), banc.sources().len()), (avant, 1));
}

/// Ce qu'un autre ordinateur peut poser pendant qu'on travaille, sous des noms que Régie pourrait avoir donnés.
#[test]
fn un_lien_pose_pendant_que_l_atelier_est_ouvert_ne_mene_nulle_part() {
    for (morceau, extension) in [("Données de Régie/fiches", "json"), ("Données de Régie/historique", "json"), ("Données de Régie/textes", "txt"), ("versions", "txt"), ("Mes vidéos", "mp4")] {
        let (banc, id) = pret();
        let morceau = if morceau == "versions" { format!("Données de Régie/{}", versions(&id)) } else { morceau.into() };
        detourner(&banc, &morceau, |i| format!("0{i:03}.{extension}"));
        banc.poser(&format!("dehors/.1.{}", "regie-tmp"), "reste", 1);
        banc.poser("bureau/film.mp4", "film", 1);
        let avant = banc.photo("dehors");
        let demande = match extension {
            "json" => json!({ "type": "renommer", "video": id, "titre": "Neuf" }),
            "txt" => json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": "après", "empreinte": crate::reperes::empreinte(b"avant") }),
            _ => json!({ "type": "copier_dans_atelier", "lieux": [banc.autoriser("bureau/film.mp4")] }),
        };
        assert_eq!(code(banc.agir(demande)), CodeErreur::HorsLimites, "{morceau}");
        assert_eq!(banc.photo("dehors"), avant, "{morceau}");
        assert_eq!(fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), "avant");
        if !morceau.contains("/textes/") {
            assert_eq!(code(banc.agir(json!({ "type": "relire_sources" }))), CodeErreur::HorsLimites, "{morceau}");
        }
        if morceau.ends_with("historique") {
            assert_eq!(code(banc.agir(json!({ "type": "historique" }))), CodeErreur::HorsLimites);
        }
        if morceau.contains("/textes/") {
            assert_eq!(code(banc.agir(json!({ "type": "lire_texte", "video": id, "chemin": "v0/s.txt" }))), CodeErreur::HorsLimites);
        }
    }
}

#[test]
fn un_lien_a_la_place_de_la_bibliotheque_des_couvertures_des_paroles_ou_des_idees_ne_mene_nulle_part() {
    for morceau in ["bibliotheque", "couvertures", "paroles", "idees"] {
        let (banc, _) = pret();
        detourner(&banc, &format!("Données de Régie/{morceau}"), |i| format!("0{i:03}.json"));
        let avant = banc.photo("dehors");
        assert_eq!(code(banc.agir(json!({ "type": "relire_sources" }))), CodeErreur::HorsLimites, "{morceau}");
        assert_eq!(banc.photo("dehors"), avant, "{morceau}");
    }
}

#[test]
fn ce_qui_s_efface_tout_seul_n_est_que_ce_que_regie_a_ecrit() {
    let (banc, id) = pret();
    let (historique, versions) = (banc.chemin("Regie/Données de Régie/historique"), banc.chemin("Regie/Données de Régie").join(versions(&id)));
    fs::create_dir_all(&versions).unwrap();
    for i in 0..150 {
        fs::write(historique.join(format!("IMG_{i:04}.jpg")), "à moi").unwrap();
        fs::write(historique.join(format!("copie {i}.json")), "à moi").unwrap();
        fs::write(versions.join(format!("facture-{i:03}.pdf")), "à moi").unwrap();
    }
    // Des dossiers au nom d'une entrée : les effacer échouerait, et bloquerait chaque action.
    (0..150).for_each(|i| fs::create_dir(historique.join(format!("{i:04}.json"))).unwrap());
    renommer(&banc, &id).unwrap();
    banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": "après", "empreinte": crate::reperes::empreinte(b"avant") }));
    let restent = |dossier: &Path, marque: &str| fs::read_dir(dossier).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().contains(marque)).count();
    assert_eq!((restent(&historique, "IMG_"), restent(&historique, "copie "), restent(&versions, "facture-")), (150, 150, 150));
    // Et ils ne prennent pas la place des vraies actions ni des vraies versions.
    assert_eq!(banc.historique().len(), 3);
    assert_eq!(restent(&versions, ".txt"), 1);
}

#[test]
fn une_fiche_qui_est_un_lien_ou_un_tube_est_signalee_sans_bloquer() {
    let (mut banc, id) = pret();
    banc.regie.fermer();
    fs::copy(banc.fichier_fiche(&id), banc.chemin("dehors.json")).unwrap();
    symlink(banc.chemin("dehors.json"), banc.chemin("Regie/Données de Régie/fiches/lien.json")).unwrap();
    let piege = banc.chemin("Regie/Données de Régie/fiches/tube.json");
    tube(&piege);
    fs::File::create(banc.chemin("Regie/Données de Régie/fiches/enorme.json")).unwrap().set_len(17 * 1024 * 1024).unwrap();
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    let Ok(Reponse::Demarrage(Demarrage { illisibles, atelier: Some(vu), .. })) = sans_figer(&banc, json!({ "type": "demarrage" }), &piege) else { unreachable!() };
    assert_eq!((illisibles, vu.sources[0].videos), (vec!["enorme.json".into(), "lien.json".into(), "tube.json".into()], 1));
}

#[test]
fn un_tube_dans_l_historique_ou_les_versions_ne_fige_rien() {
    let (banc, id) = pret();
    let piege = banc.chemin("Regie/Données de Régie/historique/zzzz.json");
    tube(&piege);
    sans_figer(&banc, json!({ "type": "historique" }), &piege).unwrap();
    let versions = banc.chemin("Regie/Données de Régie").join(versions(&id));
    fs::create_dir_all(&versions).unwrap();
    let piege = versions.join("zzzz.txt");
    tube(&piege);
    assert!(sans_figer(&banc, json!({ "type": "lire_version", "video": id, "chemin": "v0/s.txt", "version": "zzzz" }), &piege).is_err());
}
