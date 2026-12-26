//! Vider ce que Régie garde pour elle : le cache, puis les versions. Rien de l'utilisateur ne part.
use super::couvertures::{fabriquer, LIEU};
use super::historique::actions;
use super::*;
use crate::ecriture::coupure;
use std::time::{Duration, SystemTime};

fn vider(banc: &Banc, reste: &str) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "vider_reste", "reste": reste }))
}

/// Une vidéo avec deux versions de son texte, trois de sa couverture, et des fichiers de l'utilisateur dans l'atelier.
fn garni() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/v0.mp4"), "le film").unwrap();
    fs::write(banc.chemin("videos/v0/script.txt"), "un").unwrap();
    // Une couverture entre les deux écritures : sans elle, l'historique n'en ferait qu'une suite de frappes.
    for (texte, image) in [("deux", "image une"), ("trois", "image deux")] {
        let Reponse::LireTexte(lu) = banc.ok(json!({ "type": "lire_texte", "video": id, "chemin": "v0/script.txt" })) else { unreachable!() };
        banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/script.txt", "contenu": texte, "empreinte": lu.empreinte }));
        fabriquer(&banc, &id, image, None);
    }
    for relatif in ["Regie/Données de Régie/textes/a-moi.txt", "Regie/Données de Régie/couvertures/a-moi.jpg"] {
        fs::create_dir_all(banc.chemin(relatif).parent().unwrap()).unwrap();
        fs::write(banc.chemin(relatif), "à moi").unwrap();
    }
    (banc, id)
}

/// Les fichiers de Régie restés sous un dossier de son atelier.
fn gardes(banc: &Banc, dossier: &str) -> usize {
    let racine = banc.chemin("Regie/Données de Régie").join(dossier);
    walkdir::WalkDir::new(racine).into_iter().filter_map(Result::ok).filter(|e| e.file_type().is_file() && !e.file_name().to_string_lossy().starts_with("a-moi")).count()
}

/// Ligne 11, le cache.
#[test]
fn le_cache_se_vide_sauf_ce_qui_vient_de_servir() {
    let banc = Banc::pret();
    fs::create_dir_all(banc.chemin("ordi/cache")).unwrap();
    for (nom, heures) in [("vieux.mp4", 30u64), ("recent.jpg", 0)] {
        let fichier = fs::File::create(banc.chemin("ordi/cache").join(nom)).unwrap();
        fichier.set_len(1000).unwrap();
        fichier.set_modified(SystemTime::now() - Duration::from_secs(3600 * heures)).unwrap();
    }
    assert_eq!(banc.menage().restes.cache, 2000);
    vider(&banc, "cache").unwrap();
    assert_eq!(banc.menage().restes.cache, 1000);
    assert!(!banc.chemin("ordi/cache/vieux.mp4").exists() && banc.chemin("ordi/cache/recent.jpg").exists());
}

/// Ligne 11, les versions.
#[test]
fn les_versions_se_vident_et_rien_ne_s_annule_plus() {
    let (banc, id) = garni();
    let avant = banc.photo("videos");
    assert_eq!((gardes(&banc, "textes"), gardes(&banc, "couvertures"), actions(&banc, None).is_empty()), (2, 2, false));
    assert!(banc.menage().restes.versions > 0);
    vider(&banc, "versions").unwrap();
    assert_eq!((gardes(&banc, "textes"), gardes(&banc, "couvertures"), gardes(&banc, "historique")), (0, 0, 0));
    assert!(actions(&banc, None).is_empty() && actions(&banc, Some(&id)).is_empty());
    assert_eq!(banc.photo("videos"), avant);
    assert_eq!(fs::read_to_string(banc.chemin("videos").join(LIEU)).unwrap(), "image deux");
    for a_moi in ["Regie/Données de Régie/textes/a-moi.txt", "Regie/Données de Régie/couvertures/a-moi.jpg"] {
        assert_eq!(fs::read_to_string(banc.chemin(a_moi)).unwrap(), "à moi");
    }
}

/// Ligne 12.
#[test]
fn coupe_pendant_le_vidage_rien_de_l_utilisateur_ne_manque() {
    for pas in 0..200 {
        let (mut banc, _) = garni();
        let avant = banc.photo("videos");
        coupure::apres(Some(pas));
        let resultat = vider(&banc, "versions");
        coupure::apres(None);
        banc.relancer();
        assert_eq!(banc.photo("videos"), avant);
        assert!(banc.chemin("Regie/Données de Régie/textes/a-moi.txt").exists() && banc.chemin("Regie/Données de Régie/couvertures/a-moi.jpg").exists());
        // Une version manque : plus aucune annulation ne la demande.
        if gardes(&banc, "textes") < 2 || gardes(&banc, "couvertures") < 2 {
            assert!(actions(&banc, None).is_empty(), "au pas {pas}");
        }
        if resultat.is_ok() {
            assert!(pas > 4, "trop peu de pas coupés : {pas}");
            return;
        }
    }
    unreachable!("le vidage ne passe jamais")
}

/// Un coin illisible du cache ne fait pas perdre tout l'écran du ménage.
#[cfg(unix)]
#[test]
fn un_dossier_illisible_ne_compte_pas_mais_ne_bloque_rien() {
    use std::os::unix::fs::PermissionsExt;
    let banc = Banc::pret();
    fs::create_dir_all(banc.chemin("ordi/cache/clos")).unwrap();
    fs::write(banc.chemin("ordi/cache/vu"), "12345").unwrap();
    let clos = banc.chemin("ordi/cache/clos");
    fs::set_permissions(&clos, fs::Permissions::from_mode(0o000)).unwrap();
    let vu = banc.agir(json!({ "type": "menage" }));
    fs::set_permissions(&clos, fs::Permissions::from_mode(0o755)).unwrap();
    let Ok(Reponse::Menage(vu)) = vu else { unreachable!("{vu:?}") };
    assert_eq!(vu.restes.cache, 5);
}
