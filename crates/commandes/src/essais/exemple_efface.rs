//! Ce que l'effacement de l'exemple a le droit de toucher, et ce qui reste après une coupure.
use super::*;
use crate::ecriture::coupure;
use regie_formats::CodeErreur;
use std::sync::atomic::{AtomicU32, Ordering};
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
    // Coupé juste après que l'entrée est notée sur le disque : on y est, en entier, sans que l'action ait pu le dire.
    let notees = AtomicU32::new(0);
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
        match (dedans(&banc, pas), rendu.is_ok()) {
            (true, false) => drop(notees.fetch_add(1, Ordering::Relaxed)),
            (dedans, reussi) => assert_eq!(dedans, reussi, "pas {pas}"),
        }
        // Un pas sur cinq : le refaire en entier est ce qui prend du temps.
        if pas % 5 == 0 {
            assert_eq!(banc.essayer().unwrap().sources[0].videos, 8, "pas {pas}");
        }
        rendu.is_err()
    });
    assert!(coupes > 60, "trop peu de pas coupés : {coupes}");
    // Un tel pas pour chacun des deux départs, au plus.
    assert!(notees.into_inner() <= 2);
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
        // Deux pas écrivent la sortie sur le disque ; le troisième, hors de Windows, rend son nom durable.
        assert_eq!(dedans(&banc, pas), pas < 2, "pas {pas}");
        // Ensuite, un effacement raté n'empêche pas de quitter.
        assert!(rendu.is_ok() || pas < 3, "pas {pas}");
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
    // Copiée par Régie : l'original a pu être supprimé depuis.
    banc.poser("clé/vacances.mp4", "mes vacances", 1);
    let lieu = banc.autoriser("clé/vacances.mp4");
    banc.ok(json!({ "type": "copier_dans_atelier", "lieux": [lieu] }));
    fs::write(banc.chemin("ordi/exemple/Regie/Videos/vacances.txt"), "mon texte").unwrap();
    assert!(banc.quitter().exemple_garde.is_some_and(|l| banc.chemin("ordi").canonicalize().unwrap().join("exemple-garde") == Path::new(&l)));

    assert!(!banc.chemin("ordi/exemple").exists());
    let attendus = ["ma couverture", "mes images", "mes vacances", "mon texte"];
    assert_eq!(gardes(&banc), attendus);
    // La place est libre pour un exemple neuf, et ce qui est gardé le reste.
    assert_eq!(banc.essayer().unwrap().sources[0].videos, 8);
    banc.quitter();
    assert_eq!(gardes(&banc), attendus);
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
