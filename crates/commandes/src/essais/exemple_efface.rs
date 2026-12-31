//! Ce que l'effacement de l'exemple a le droit de toucher, et ce qui reste après une coupure.
use super::*;
use crate::ecriture::coupure;
use regie_formats::CodeErreur;
use walkdir::WalkDir;

const VIDEOS: &str = "ordi/exemple/Potager au balcon";

/// Le contenu de chaque fichier gardé, là où l'appli dit qu'ils sont.
fn gardes(banc: &Banc) -> Vec<String> {
    let Some(lieu) = banc.demarrage().exemple_garde else { return Vec::new() };
    let fichiers = WalkDir::new(lieu).into_iter().map(Result::unwrap).filter(|e| e.file_type().is_file());
    let mut contenus: Vec<String> = fichiers.map(|e| fs::read_to_string(e.path()).unwrap()).collect();
    contenus.sort();
    contenus
}

const PAS_MAX: u32 = 400;

/// Coupe au pas 0, puis 1, puis 2… `essai` rend faux quand rien n'est plus coupé. À plusieurs fils : chaque pas refait l'exemple entier.
fn a_chaque_pas(essai: impl Fn(u32) -> bool + Sync) -> usize {
    const FILS: usize = 6;
    let essai = &essai;
    let coupes: usize = std::thread::scope(|portee| {
        let fils: Vec<_> = (0..FILS as u32).map(|premier| portee.spawn(move || (premier..PAS_MAX).step_by(FILS).take_while(|pas| essai(*pas)).count())).collect();
        fils.into_iter().map(|f| f.join().unwrap()).sum()
    });
    assert!(coupes < PAS_MAX as usize, "ça ne finit jamais");
    coupes
}

/// Dedans avec tout, ou dehors sans rien : jamais entre les deux.
fn dedans(banc: &Banc, pas: u32) -> bool {
    let atelier = banc.demarrage().atelier;
    match &atelier {
        Some(a) => assert!(a.exemple && a.sources[0].videos == 8 && a.sources[0].presente, "pas {pas}"),
        None => assert!(!banc.chemin("ordi/exemple").join("exemple-regie.json").exists(), "pas {pas}"),
    }
    atelier.is_some()
}

#[test]
fn coupe_en_entrant_on_n_est_pas_dedans_et_l_exemple_se_refait() {
    let coupes = a_chaque_pas(|pas| {
        let mut banc = Banc::nu();
        // Un pas sur cinq part d'un exemple abîmé à la main : les réglages, sur le disque, disent encore qu'on y est.
        if pas % 5 == 1 {
            banc.essayer().unwrap();
            fs::remove_dir_all(banc.chemin("ordi/exemple/Regie")).unwrap();
        }
        coupure::apres(Some(pas));
        let rendu = banc.essayer();
        coupure::apres(None);
        banc.relancer();
        assert_eq!(dedans(&banc, pas), rendu.is_ok(), "pas {pas}");
        // Un pas sur cinq : le refaire en entier est ce qui prend du temps.
        if pas % 5 == 0 {
            assert_eq!(banc.essayer().unwrap().sources[0].videos, 8, "pas {pas}");
        }
        rendu.is_err()
    });
    assert!(coupes > 60, "trop peu de pas coupés : {coupes}");
}

#[test]
fn coupe_en_sortant_le_demarrage_suivant_finit() {
    let coupes = a_chaque_pas(|pas| {
        let mut banc = Banc::nu();
        banc.essayer().unwrap();
        coupure::apres(Some(pas));
        let rendu = banc.agir(json!({ "type": "quitter_exemple" }));
        coupure::apres(None);
        let entier = !banc.chemin("ordi/exemple").exists();
        banc.relancer();
        assert_eq!(dedans(&banc, pas), rendu.is_err(), "pas {pas}");
        // Une fois la sortie notée, un effacement raté n'empêche pas de quitter.
        assert!(rendu.is_ok() || pas < 2, "pas {pas}");
        !entier
    });
    assert!(coupes > 20, "trop peu de pas coupés : {coupes}");
}

/// Comme un fichier encore lu sous Windows.
#[cfg(unix)]
#[test]
fn un_effacement_refuse_se_retente_au_demarrage() {
    use std::os::unix::fs::PermissionsExt;
    let mut banc = Banc::nu();
    banc.essayer().unwrap();
    let verrouille = banc.chemin(VIDEOS).join("Fraises suspendues");
    fs::set_permissions(&verrouille, fs::Permissions::from_mode(0o555)).unwrap();
    assert!(banc.quitter().atelier.is_none());
    assert!(verrouille.join("fraises.mp4").is_file());
    assert!(!banc.chemin(VIDEOS).join("Radis en 25 jours").exists(), "le reste part quand même");
    banc.relancer();
    assert!(verrouille.exists() && banc.demarrage().atelier.is_none());
    fs::set_permissions(&verrouille, fs::Permissions::from_mode(0o755)).unwrap();
    banc.relancer();
    assert!(!banc.chemin("ordi/exemple").exists() && gardes(&banc).is_empty());
}

#[test]
fn un_dossier_qui_n_est_pas_l_exemple_ne_se_touche_pas() {
    let mut banc = Banc::nu();
    for marque in [None, Some("{}"), Some("pas du json"), Some(r#"{"version":1}"#)] {
        banc.poser("ordi/exemple/Regie/mariage.mp4", "mes images", 1);
        banc.poser("ordi/exemple/notes.txt", "mes notes", 1);
        if let Some(texte) = marque {
            banc.poser("ordi/exemple/exemple-regie.json", texte, 1);
        }
        let avant = banc.photo("ordi/exemple");
        assert_eq!(banc.essayer().map(|_| ()).unwrap_err().code, CodeErreur::DemandeInvalide, "{marque:?}");
        banc.relancer();
        banc.quitter();
        assert_eq!(banc.photo("ordi/exemple"), avant, "{marque:?}");
    }
}

/// Le vrai exemple d'une autre appli, ou une copie : au bout d'un lien, ce n'est pas le nôtre.
#[cfg(unix)]
#[test]
fn un_lien_a_la_place_de_l_exemple_ne_mene_nulle_part() {
    let mut banc = Banc::nu();
    banc.essayer().unwrap();
    banc.regie.fermer();
    fs::rename(banc.chemin("ordi/exemple"), banc.chemin("ailleurs")).unwrap();
    std::os::unix::fs::symlink(banc.chemin("ailleurs"), banc.chemin("ordi/exemple")).unwrap();
    let avant = banc.photo("ailleurs");
    banc.relancer();
    assert!(banc.demarrage().atelier.is_none(), "on n'entre pas dans un exemple par un lien");
    assert_eq!(banc.essayer().map(|_| ()).unwrap_err().code, CodeErreur::DemandeInvalide);
    banc.quitter();
    assert_eq!(banc.photo("ailleurs"), avant);
}

#[cfg(unix)]
#[test]
fn un_lien_dans_l_exemple_n_est_pas_suivi() {
    let mut banc = Banc::nu();
    banc.poser("films/mariage.mp4", "mes images", 1);
    banc.poser("autre/atelier.json", "{}", 1);
    let avant = (banc.photo("films"), banc.photo("autre"));
    banc.essayer().unwrap();
    std::os::unix::fs::symlink(banc.chemin("films"), banc.chemin(VIDEOS).join("films")).unwrap();
    // L'atelier de l'exemple remplacé par un lien vers un autre : rien ne s'écrit ni ne s'efface au bout.
    banc.regie.fermer();
    fs::rename(banc.chemin("ordi/exemple/Regie"), banc.chemin("ordi/exemple/Regie-avant")).unwrap();
    std::os::unix::fs::symlink(banc.chemin("autre"), banc.chemin("ordi/exemple/Regie")).unwrap();
    banc.relancer();
    assert!(banc.demarrage().atelier.is_none() && !banc.chemin("ordi/exemple").exists());
    assert_eq!((banc.photo("films"), banc.photo("autre")), avant);
}

#[test]
fn les_fichiers_que_l_utilisateur_y_a_mis_sont_gardes_a_part() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    let tomates = banc.chemin(VIDEOS).join("Tomates cerises en pot");
    fs::write(tomates.join("mon export.mp4"), "mes images").unwrap();
    fs::write(tomates.join("couverture.jpg"), "ma couverture").unwrap();
    fs::write(tomates.join("script.txt"), "retouché en essayant").unwrap();
    fs::write(tomates.join("idées.md"), "écrit en essayant").unwrap();
    fs::write(tomates.join("vide.txt"), "").unwrap();
    // Copiée par Régie : l'original a pu être supprimé depuis.
    banc.poser("clé/vacances.mp4", "mes vacances", 1);
    let lieu = banc.autoriser("clé/vacances.mp4");
    banc.ok(json!({ "type": "copier_dans_atelier", "lieux": [lieu] }));
    fs::write(banc.chemin("ordi/exemple/Regie/Mes vidéos/vacances.txt"), "mon texte").unwrap();
    assert!(banc.quitter().exemple_garde.is_some_and(|l| dunce::canonicalize(banc.chemin("ordi")).unwrap().join("exemple-garde") == Path::new(&l)));

    assert!(!banc.chemin("ordi/exemple").exists());
    let attendus = ["ma couverture", "mes images", "mes vacances", "mon texte", "écrit en essayant"];
    assert_eq!(gardes(&banc), attendus);
    // La place est libre pour un exemple neuf, et ce qui est gardé le reste.
    assert_eq!(banc.essayer().unwrap().sources[0].videos, 8);
    banc.quitter();
    assert_eq!(gardes(&banc), attendus);
}

/// Un dossier à lui, glissé dans l'exemple pour voir comment Régie le range.
#[test]
fn un_texte_que_l_utilisateur_y_a_glisse_est_garde() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    banc.poser(&format!("{VIDEOS}/Mon mariage/script.txt"), "mon script", 1);
    banc.poser(&format!("{VIDEOS}/Mon mariage/discours.md"), "mon discours", 1);
    banc.poser("ordi/exemple/journal.txt", "mon journal", 1);
    banc.quitter();
    assert_eq!(gardes(&banc), ["mon discours", "mon journal", "mon script"]);
}

/// Dans son atelier comme dans ses données, Régie reconnaît ce qu'elle a écrit ; le reste n'est pas à elle.
#[test]
fn dans_l_atelier_de_l_exemple_seul_part_ce_que_regie_y_ecrit() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    let id = banc.videos().into_iter().find(|v| v.titre.starts_with("Tomates")).unwrap().id;
    // Une version d'un texte, une image gardée, une fiche de la bibliothèque et leurs entrées d'historique : elles partent.
    let script = "Tomates cerises en pot/script.txt";
    let empreinte = crate::reperes::empreinte(&fs::read(banc.chemin("ordi/exemple/Potager au balcon").join(script)).unwrap());
    banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": script, "contenu": "retouché", "empreinte": empreinte }));
    let versions = WalkDir::new(banc.chemin("ordi/exemple/Regie/Données de Régie/textes")).into_iter().filter(|e| e.as_ref().unwrap().file_type().is_file()).count();
    super::bibliotheque::changer(&banc, "son", |_| {}).unwrap();
    let couverture = {
        let mut etat = banc.regie.etat().unwrap();
        crate::couvertures::garder(&etat.atelier(&banc.regie.lieux.donnees).unwrap().racine, &id, b"une image").unwrap()
    };
    assert_eq!((versions, banc.historique()), (1, vec!["Élément changé".to_owned(), "Texte modifié".to_owned()]));
    // Des paroles portent l'identifiant de leur vidéo.
    let paroles = format!("Regie/Données de Régie/paroles/{id}.json");
    banc.poser(&format!("ordi/exemple/{paroles}"), json!({ "version": 1, "video": id }).to_string(), 1);
    let regie = |relatif: String| banc.chemin("ordi/exemple/Regie/Données de Régie").join(relatif);
    assert!(regie(format!("historique/{id}")).is_dir() && regie(format!("couvertures/{id}/{couverture}.jpg")).is_file() && regie("bibliotheque/son.json".into()).is_file());
    // Au nom d'une image gardée, sans en être une.
    let photo = format!("Regie/Données de Régie/couvertures/a/{}.jpg", "0".repeat(64));
    let siens = [
        "Regie/contrat signé.pdf", "Regie/atelier.txt", "Regie/Mes rushs/mariage.mp4",
        // Rangés parmi les siens, sous un nom presque pareil.
        "Regie/Données de Régie/fiches/photo de famille.jpg", "Regie/Données de Régie/fiches/photo.json", "Regie/Données de Régie/fiches/à moi/a.json", "Regie/Données de Régie/historique/a.json", "Regie/Données de Régie/historique/a.txt",
        // Le son et sa preuve, copiés là par Régie : l'original a pu être supprimé depuis.
        "Regie/Bibliothèque/Musiques/morceau.mp3", "Regie/Bibliothèque/à moi.txt", "Regie/Données de Régie/bibliotheque/son/morceau.mp3", "Regie/Données de Régie/bibliotheque/son/preuves/facture.pdf", "Regie/Données de Régie/bibliotheque/recette.json", "Regie/Données de Régie/idees/à moi.json", "Regie/Données de Régie/idees/recette.json", "Regie/Projets/film/film.mp4",
        "Regie/Données de Régie/paroles/chanson.json", "Regie/Données de Régie/paroles/chanson.txt",
        "Regie/Données de Régie/historique/a/b.json", "Regie/Données de Régie/historique/a/b/c.json", "Regie/Données de Régie/couvertures/a/photo.jpg", &photo,
        "Regie/Données de Régie/textes/roman.txt", "Regie/Données de Régie/textes/a/roman/a.txt", "ordinateur/impôts.json", "ordinateur/cache/impôts.pdf",
    ];
    siens.iter().for_each(|s| banc.poser(&format!("ordi/exemple/{s}"), s, 1));
    banc.quitter();
    let mut attendus = siens.to_vec();
    attendus.sort();
    assert_eq!(gardes(&banc), attendus);
}

/// Une vidéo créée en essayant : un script vide part, un script où l'on a écrit se garde.
#[test]
fn un_script_ecrit_dans_l_exemple_est_garde_et_un_script_vide_ne_l_est_pas() {
    let banc = Banc::nu();
    let liste = banc.essayer().unwrap().fiche.listes.remove(0).id;
    for titre in ["Vide", "Écrite"] {
        banc.ok(json!({ "type": "creer_video", "titre": titre, "liste": liste, "idee": null, "accroche": null, "source": null }));
    }
    banc.idee("idee", "Une idée en essayant");
    banc.poser("ordi/exemple/Regie/Mes vidéos/Écrite/1 Script/script.txt", "mon script", 1);
    banc.quitter();
    assert_eq!(gardes(&banc), ["mon script"]);
}

/// Un disque qui ne distingue pas les majuscules copie dans le dossier « mes vidéos » déjà là, et garde ce nom.
#[test]
fn la_copie_d_un_depot_reste_quel_que_soit_le_nom_ecrit_du_dossier() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    fs::remove_dir(banc.chemin("ordi/exemple/Regie/Mes vidéos")).unwrap();
    fs::create_dir(banc.chemin("ordi/exemple/Regie/mes vidéos")).unwrap();
    banc.poser("clé/vacances.mp4", "mes vacances", 1);
    let lieu = banc.autoriser("clé/vacances.mp4");
    banc.ok(json!({ "type": "copier_dans_atelier", "lieux": [lieu] }));
    banc.quitter();
    assert_eq!(gardes(&banc), ["mes vacances"]);
}

#[test]
fn une_autre_fenetre_dans_l_exemple_l_empeche_de_s_effacer() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    let autre = ouvrir(banc.dossier.path(), "ordi");
    let avant = banc.photo(VIDEOS);
    autre.agir(action(json!({ "type": "quitter_exemple" }))).unwrap();
    assert_eq!(banc.photo(VIDEOS), avant);
    assert_eq!(banc.videos().len(), 8);
    banc.quitter();
    assert!(!banc.chemin("ordi/exemple").exists());
}

/// Ouvrir un tube attendrait pour toujours, et la marque se lit à chaque démarrage.
#[cfg(unix)]
#[test]
fn une_marque_qui_est_un_tube_ne_fige_rien() {
    use super::fabrique::{sans_figer, tube};
    let banc = Banc::nu();
    fs::create_dir_all(banc.chemin("ordi/exemple")).unwrap();
    let piege = banc.chemin("ordi/exemple/exemple-regie.json");
    tube(&piege);
    assert_eq!(sans_figer(&banc, json!({ "type": "essayer_exemple" }), &piege).map(|_| ()).unwrap_err().code, CodeErreur::DemandeInvalide);
}

/// Un disque de ce format change la forme des accents, et y ajoute des fichiers `._…` qui vont et viennent avec les autres.
/// `hdiutil create -size 40m -fs ExFAT -volname essai essai.dmg`, puis `hdiutil attach essai.dmg`.
#[test]
#[ignore = "demande un disque exFAT, donné par REGIE_DISQUE"]
fn sur_un_disque_exfat_l_exemple_se_fabrique_puis_s_efface() {
    let dossier = tempfile::tempdir_in(std::env::var("REGIE_DISQUE").unwrap()).unwrap();
    fs::create_dir(dossier.path().join("perso")).unwrap();
    let regie = ouvrir(dossier.path(), "ordi");
    let banc = Banc { dossier, regie };
    assert_eq!(banc.essayer().unwrap().sources[0].videos, 8);
    banc.quitter();
    assert!(!banc.chemin("ordi/exemple").exists() && gardes(&banc).is_empty());
    banc.essayer().unwrap();
    banc.poser("ordi/exemple/Regie/Mes vidéos/À moi/été.mp4", "à moi", 1);
    banc.quitter();
    assert!(!banc.chemin("ordi/exemple").exists());
    let gardes = WalkDir::new(banc.demarrage().exemple_garde.unwrap()).into_iter().map(Result::unwrap);
    let gardes: Vec<_> = gardes.filter(|e| e.file_type().is_file() && !e.file_name().to_string_lossy().starts_with("._")).collect();
    assert!(gardes.len() == 1 && fs::read(gardes[0].path()).unwrap() == "à moi".as_bytes(), "{gardes:?}");
}

/// Un export dans un dossier de l'exemple y laisse sa note : elle est à Régie.
#[test]
fn la_note_des_copies_ne_fait_pas_garder_l_exemple() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    fs::write(banc.chemin("ordi/exemple/Regie/Données de Régie/copies.json"), r#"{"version":1,"copies":[]}"#).unwrap();
    assert!(banc.quitter().atelier.is_none());
    assert!(!banc.chemin("ordi/exemple").exists() && gardes(&banc).is_empty());
}
