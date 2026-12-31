//! Ce qu'une vidéo utilise : montré comme tel, jamais proposé seul.
use super::menage::{contenu, ou, piece, poser};
use super::*;
use regie_formats::{BilanMenage, Role};

fn utilisateurs(bilan: &BilanMenage) -> Vec<(String, Option<String>)> {
    let tous = bilan.doublons.iter().flat_map(|d| &d.exemplaires).chain(&bilan.oublies);
    let mut lus: Vec<_> = tous.map(|f| (ou(f), f.utilise_par.clone())).collect();
    lus.sort();
    lus
}

/// Ligne 3.
#[test]
fn tout_ce_qu_une_fiche_cite_est_protege() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let roles = [(Role::Regarder, "regarder"), (Role::Finale, "finale"), (Role::Couverture, "couverture"), (Role::Script, "script"), (Role::Legende, "legende")];
    let mut cites: Vec<&str> = roles.iter().map(|(_, n)| *n).collect();
    cites.extend(["fabrique", "depart", "\u{e9}t\u{e9}", "Film"]);
    for (rang, nom) in cites.iter().enumerate() {
        let disque = if *nom == "Film" { "film" } else { nom };
        poser(&banc, &format!("videos/{disque}.mp4"), &contenu(rang as u8));
        poser(&banc, &format!("videos/copies/{rang}.mp4"), &contenu(rang as u8));
    }
    banc.citer(&id, |f| {
        for (role, nom) in roles {
            f.pieces.insert(role, piece(&format!("{nom}.mp4")));
        }
        let fabrique = regie_formats::Fabrique { chemin: "fabrique.mp4".into(), empreintes: Vec::new(), sous_titres: Vec::new(), depart: Some("depart.mp4".into()), reglages: String::new(), element: None, le: maintenant() };
        f.fabriques.insert(Role::Finale, fabrique);
        // L'accent décomposé, puis la majuscule que le disque ne distingue pas.
        f.fabriques.insert(Role::Regarder, regie_formats::Fabrique { chemin: "e\u{301}te\u{301}.mp4".into(), empreintes: Vec::new(), sous_titres: Vec::new(), depart: Some("Film.mp4".into()), reglages: String::new(), element: None, le: maintenant() });
    });
    let bilan = banc.bilan();
    assert_eq!(bilan.doublons.len(), cites.len());
    for (ou, utilise) in utilisateurs(&bilan) {
        assert_eq!(utilise.is_some(), !ou.starts_with("s:copies/"), "{ou}");
    }
    // Tous les exemplaires protégés : rien à proposer.
    for rang in 0..cites.len() {
        fs::remove_file(banc.chemin(&format!("videos/copies/{rang}.mp4"))).unwrap();
    }
    poser(&banc, "videos/a.mp4", &contenu(99));
    poser(&banc, "videos/b.mp4", &contenu(99));
    banc.citer(&id, |f| {
        f.pieces.insert(Role::Regarder, piece("a.mp4"));
        f.pieces.insert(Role::Finale, piece("b.mp4"));
    });
    assert!(banc.bilan().doublons.is_empty());
}

/// Ligne 3 bis, la recherche : le refus de jeter est dans `menage_jeter`.
#[test]
fn deux_sources_qui_se_recouvrent_se_protegent() {
    let banc = Banc::pret();
    banc.poser_source("t", "videos/2026");
    let id = banc.poser_fiches(1).remove(0);
    poser(&banc, "videos/2026/x.mp4", &contenu(1));
    poser(&banc, "videos/copie.mp4", &contenu(1));
    banc.citer(&id, |f| {
        f.source = Id::try_from("t".to_owned()).unwrap();
        f.pieces.insert(Role::Regarder, piece("x.mp4"));
    });
    let bilan = banc.bilan();
    let lus = utilisateurs(&bilan);
    assert_eq!(lus.len(), 2, "{lus:?}");
    assert_eq!(lus.iter().filter(|(_, u)| u.is_some()).count(), 1);
    assert!(lus.iter().all(|(ou, u)| u.is_some() == ou.ends_with("x.mp4")), "{lus:?}");
}

/// Une fiche venue de quelqu'un d'autre peut citer n'importe quel chemin : hors de son dossier, il ne se regarde même pas.
#[test]
fn un_chemin_qui_sort_de_son_dossier_ne_protege_rien() {
    let banc = Banc::pret();
    banc.poser_source("t", "autres");
    let id = banc.poser_fiches(1).remove(0);
    poser(&banc, "autres/a.mp4", &contenu(1));
    poser(&banc, "autres/b.mp4", &contenu(1));
    for dehors in ["../autres/a.mp4".to_owned(), banc.chemin("autres/a.mp4").to_str().unwrap().to_owned()] {
        banc.citer(&id, |f| drop(f.pieces.insert(Role::Regarder, piece(&dehors))));
        assert!(utilisateurs(&banc.bilan()).iter().all(|(_, par)| par.is_none()), "{dehors}");
    }
}
