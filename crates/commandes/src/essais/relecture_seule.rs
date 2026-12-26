//! La relecture que personne ne demande : elle retrouve et ajoute sans rien laisser à annuler, et jamais ce qui s'écrit encore.
use super::fabrique::vieillir;
use super::*;

fn deux_videos() -> Banc {
    let banc = Banc::sans_source();
    banc.poser("s/lac/film.mp4", "lac", 0);
    banc.poser("s/ville/clip.mp4", "ville", 0);
    assert_eq!(banc.ajouter("s", "dossier").ajoutees, 2);
    banc
}

/// Comme si l'utilisateur revenait dans la fenêtre bien plus tard.
fn revenir(banc: &Banc) {
    banc.regie.relecture.oublier();
    banc.regie.relire_seule();
}

#[test]
fn ce_qui_a_bouge_se_voit_sans_rien_a_annuler() {
    let banc = deux_videos();
    let (lac, passees) = (banc.fiches()["lac"].id.clone(), banc.historique());
    fs::create_dir_all(banc.chemin("s/faites")).unwrap();
    fs::rename(banc.chemin("s/lac"), banc.chemin("s/faites/lac")).unwrap();
    banc.poser("s/plage/plage.mp4", "plage", 0);
    revenir(&banc);
    let fiches = banc.fiches();
    assert_eq!((fiches.len(), &fiches["lac"].id, fiches["lac"].dossier.as_str()), (3, &lac, "faites/lac"));
    // Annulée, elle reviendrait au prochain retour dans la fenêtre.
    assert_eq!(banc.historique(), passees);
    // Retirée, elle ne revient pas.
    banc.ok(json!({ "type": "retirer_videos", "videos": [fiches["plage"].id] }));
    revenir(&banc);
    assert_eq!(banc.fiches().len(), 2);
}

#[test]
fn une_video_qui_s_ecrit_encore_attend_la_fois_suivante() {
    let banc = deux_videos();
    fs::create_dir_all(banc.chemin("s/plage")).unwrap();
    fs::write(banc.chemin("s/plage/plage.mp4"), "pla").unwrap();
    revenir(&banc);
    assert_eq!(banc.fiches().len(), 2);
    vieillir(&banc.chemin("s/plage/plage.mp4"), 0);
    // Tout de suite après, elle ne relit pas.
    banc.regie.relire_seule();
    assert_eq!(banc.fiches().len(), 2);
    revenir(&banc);
    assert_eq!(banc.fiches().len(), 3);
}

#[test]
fn un_dossier_debranche_ne_fait_pas_de_bruit() {
    let banc = deux_videos();
    fs::rename(banc.chemin("s"), banc.chemin("ailleurs")).unwrap();
    let avant = banc.photo("Regie");
    revenir(&banc);
    assert!(banc.photo("Regie") == avant);
}
