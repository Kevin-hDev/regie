//! Une vidéo ouverte : ses fichiers, et eux seuls. Et ce qui arrive quand on lui en désigne un autre.
use super::*;
use regie_formats::{Genre, Role};

#[test]
fn les_fichiers_d_une_video_viennent_avec_leur_role_et_leur_adresse() {
    let banc = Banc::sans_source();
    banc.poser("clips/lac/film.mp4", "film", 2);
    banc.poser("clips/lac/script.txt", "texte", 1);
    banc.poser("clips/lac/prises/un.mov", "prise", 0);
    banc.poser("clips/lac/.cache", "x", 0);
    banc.poser("clips/mer/film.mp4", "autre", 1);
    banc.ajouter("clips", "dossier");
    let detail = banc.detail("lac");
    let vus: Vec<_> = detail.fichiers.iter().map(|f| (f.chemin.as_str(), f.role, f.genre, f.adresse.is_some())).collect();
    assert_eq!(vus, [("lac/film.mp4", Some(Role::Regarder), Genre::Video, true), ("lac/script.txt", Some(Role::Script), Genre::Texte, false), ("lac/prises/un.mov", None, Genre::Video, true)]);
    assert!(!detail.tronque && detail.fiche.id == detail.vue.id);
    assert_eq!(code(banc.agir(json!({ "type": "video", "video": "00000000-0000-4000-8000-000000000000" }))), regie_formats::CodeErreur::Introuvable);
}

#[test]
fn cinq_cents_fichiers_au_plus_et_c_est_dit() {
    let banc = Banc::sans_source();
    (0..510).for_each(|i| banc.poser(&format!("clips/lac/prise {i}.mp4"), format!("{i}"), i));
    banc.ajouter("clips", "dossier");
    let detail = banc.detail("lac");
    assert!(detail.tronque && detail.fichiers.len() == 500 && detail.fichiers[0].role == Some(Role::Regarder));
}

#[test]
fn en_vrac_les_fichiers_des_autres_videos_ne_se_montrent_pas() {
    let banc = Banc::sans_source();
    for (nom, minute) in [("un.mp4", 1), ("deux.mp4", 2), ("notes.pdf", 1)] {
        banc.poser(&format!("clips/{nom}"), nom, minute);
    }
    banc.ajouter("clips", "fichier");
    let noms = |titre: &str| banc.detail(titre).fichiers.into_iter().map(|f| f.nom).collect::<Vec<_>>();
    assert_eq!((noms("un"), noms("deux")), (vec!["un.mp4".into(), "notes.pdf".into()], vec!["deux.mp4".into(), "notes.pdf".into()]));
}

/// Un ordinateur a écrit « é » en un signe, l'autre en deux : c'est le même dossier, et le même voisin.
#[test]
fn en_vrac_un_accent_ecrit_autrement_ne_montre_pas_le_fichier_d_une_autre_video() {
    use unicode_normalization::UnicodeNormalization;
    let mut banc = Banc::sans_source();
    for (nom, minute) in [("un.mp4", 1), ("deux.mp4", 2)] {
        banc.poser(&format!("clips/été/{nom}"), nom, minute);
    }
    banc.ajouter("clips", "fichier");
    let deux = banc.vue("deux").id;
    banc.ailleurs(&deux, |f| f.dossier = if f.dossier.nfd().eq(f.dossier.chars()) { f.dossier.nfc().collect() } else { f.dossier.nfd().collect() });
    banc.relancer();
    assert_eq!(banc.detail("un").fichiers.into_iter().map(|f| f.nom).collect::<Vec<_>>(), ["un.mp4"]);
}

#[test]
fn en_vrac_le_fichier_qu_on_quitte_ne_revient_pas_comme_une_video_de_plus() {
    let banc = Banc::sans_source();
    banc.poser("clips/film.mp4", "un", 1);
    banc.ajouter("clips", "fichier");
    let id = banc.vue("film").id;
    banc.poser("clips/versions/film v2.mp4", "deux", 2);
    let designer = |chemin: Value| banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": chemin }));
    designer(json!("versions/film v2.mp4"));
    let avant = banc.fiche(&id);
    assert_eq!((banc.relire(), banc.videos().len()), (regie_formats::Bilan { ajoutees: 0, retrouvees: 0, introuvables: 0, sources_absentes: 0 }, 1));
    assert_eq!((banc.fiche(&id), banc.historique().len()), (avant, 2));
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!((banc.historique().len(), &banc.sources()[0].ignores), (2, &vec![]));
    designer(json!(null));
    banc.relire();
    assert!(banc.videos().iter().all(|v| v.id == id || v.titre != "film"));
}

#[test]
fn laisser_regie_choisir_remet_tout_de_suite_le_fichier_reconnu() {
    let banc = Banc::sans_source();
    banc.poser("clips/lac/lac FINAL.mp4", "final", 1);
    banc.poser("clips/lac/brouillon.mp4", "brouillon", 2);
    banc.ajouter("clips", "dossier");
    let id = banc.vue("lac").id;
    let designer = |chemin: Value| banc.agir(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": chemin }));
    let regarde = || banc.fiche(&id).pieces.get(&Role::Regarder).map(|p| (p.chemin.clone(), p.choisi));
    let final_reconnu = Some(("lac/lac FINAL.mp4".to_owned(), false));
    designer(json!("lac/brouillon.mp4")).unwrap();
    let choix = regarde();
    designer(json!(null)).unwrap();
    assert_eq!((regarde(), banc.fiche(&id).ecartes.is_empty()), (final_reconnu.clone(), true));
    assert_eq!(banc.fiche(&id).pieces[&Role::Regarder].repere.bouts.len(), 64);
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(regarde(), choix);
    // Le choix rendu à Régie suit le dossier : un nouvel export final le remplace à la relecture.
    designer(json!(null)).unwrap();
    fs::remove_file(banc.chemin("clips/lac/lac FINAL.mp4")).unwrap();
    banc.poser("clips/lac/lac FINAL 2.mp4", "final 2", 3);
    banc.relire();
    assert_eq!(regarde(), Some(("lac/lac FINAL 2.mp4".into(), false)));
    // Le dossier parti, rien ne dit quoi choisir : le choix en place reste.
    fs::rename(banc.chemin("clips/lac"), banc.chemin("lac")).unwrap();
    assert!(designer(json!(null)).is_err() && regarde().is_some());
}
