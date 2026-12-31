//! « Retirer de Montages » : la vidéo quitte la page, garde son étape et son montage, et y revient quand on s'y remet.
use super::connus::{jardin, monter};
use super::*;
use crate::essais::historique::{actions, basculer};
use regie_formats::{Etape, VideoVue};

fn de_la_page(banc: &Banc, id: &Id) -> VideoVue {
    let Reponse::Videos(videos) = banc.ok(json!({ "type": "videos" })) else { unreachable!() };
    videos.into_iter().find(|v| v.id == *id).unwrap()
}

/// Dans « Montages » ou non ; elle a son montage dans tous les cas.
fn y_est(banc: &Banc, id: &Id) -> bool {
    let vue = de_la_page(banc, id);
    assert!(vue.montage);
    !vue.hors_montages
}

fn sortir(banc: &Banc, ids: &[&Id]) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "retirer_montages", "videos": ids }))
}

fn montees() -> (Banc, Id, Id) {
    let (banc, rosiers, semis) = jardin();
    banc.poser("jardin/rosiers/prise-2.mp4", "rosiers deux", 2);
    for video in [&rosiers, &semis] {
        monter(&banc, video, "jardin", &["rosiers/prise-2.mp4"]);
        banc.ok(json!({ "type": "classer", "videos": [video], "etape": { "type": "publiee" } }));
    }
    (banc, rosiers, semis)
}

#[test]
fn elle_quitte_la_page_avec_son_etape_et_son_montage() {
    let (banc, rosiers, semis) = montees();
    let (montage, fichiers) = (fs::read(fichier(&banc, &rosiers)).unwrap(), banc.photo("jardin"));
    sortir(&banc, &[&rosiers]).unwrap();
    assert_eq!((y_est(&banc, &rosiers), y_est(&banc, &semis)), (false, true));
    assert_eq!((de_la_page(&banc, &rosiers).etape, fs::read(fichier(&banc, &rosiers)).unwrap(), banc.photo("jardin")), (Etape::Publiee, montage, fichiers));
    assert_eq!(actions(&banc, Some(&rosiers))[0].quoi, "Vidéo retirée de Montages");
    basculer(&banc, "annuler");
    assert!(y_est(&banc, &rosiers));
    basculer(&banc, "retablir");
    assert!(!y_est(&banc, &rosiers));
}

#[test]
fn plusieurs_font_une_action_et_la_refaire_n_en_fait_pas_d_autre() {
    let (banc, rosiers, semis) = montees();
    let avant = banc.historique().len();
    sortir(&banc, &[&rosiers, &semis, &rosiers]).unwrap();
    sortir(&banc, &[&semis]).unwrap();
    assert_eq!((banc.historique().len() - avant, actions(&banc, None)[0].quoi.as_str()), (1, "2 vidéos retirées de Montages"));
    assert!(!y_est(&banc, &rosiers) && !y_est(&banc, &semis));
}

#[test]
fn monter_ou_changer_le_montage_l_y_remet() {
    let (banc, rosiers, semis) = montees();
    let montage = fs::read(fichier(&banc, &rosiers)).unwrap();
    sortir(&banc, &[&rosiers, &semis]).unwrap();
    banc.ok(json!({ "type": "monter", "video": rosiers }));
    assert!(y_est(&banc, &rosiers) && fs::read(fichier(&banc, &rosiers)).unwrap() == montage);
    assert_eq!(actions(&banc, Some(&rosiers))[0].quoi, "Vidéo remise dans Montages");
    let revision = vu(&banc, &semis).montage.revision;
    let mut pose = poser_plan("p", 0.0, 2.0);
    pose["plan"]["media"] = json!("m0");
    banc.ok(json!({ "type": "changer_montage", "video": semis, "revision": revision, "geste": "ajouter", "aimant": true, "changements": [pose] }));
    assert!(y_est(&banc, &semis));
    // Déjà revenue : rien à remettre, rien à noter.
    let avant = banc.historique();
    banc.ok(json!({ "type": "monter", "video": semis }));
    assert_eq!(banc.historique(), avant);
}

/// Régie met seule le montage à jour : ce n'est pas un geste sur le montage.
#[test]
fn un_fichier_renomme_ne_l_y_remet_pas() {
    let (banc, rosiers, semis) = montees();
    sortir(&banc, &[&rosiers]).unwrap();
    fs::rename(banc.chemin("jardin/rosiers/prise-2.mp4"), banc.chemin("jardin/rosiers/prise-9.mp4")).unwrap();
    banc.relire();
    assert!(fs::read_to_string(fichier(&banc, &rosiers)).unwrap().contains("prise-9.mp4"));
    assert_eq!((y_est(&banc, &rosiers), y_est(&banc, &semis)), (false, true));
}

#[test]
fn sans_montage_rien_ne_bouge_pour_aucune() {
    let (banc, rosiers, semis) = jardin();
    monter(&banc, &rosiers, "jardin", &["rosiers/prise-1.mp4"]);
    let avant = banc.photo("Regie");
    assert_eq!(sortir(&banc, &[&rosiers, &semis]).unwrap_err().message, "Cette vidéo n'a pas de montage. Commence par « Monter ».");
    assert_eq!(banc.photo("Regie"), avant);
    assert!(y_est(&banc, &rosiers));
}
