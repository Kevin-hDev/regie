//! Une vidéo créée dans un dossier précis de l'utilisateur, avec ou sans les six places de Régie.
use super::*;
use regie_formats::{CodeErreur, Role};

fn demande(banc: &Banc, vers: &str, places: bool) -> Value {
    let liste = banc.demarrage().atelier.unwrap().fiche.listes.remove(0).id;
    json!({ "type": "creer_video", "titre": "Le lac", "liste": liste, "idee": null, "accroche": null, "source": null, "lieu": banc.autoriser(vers), "places": places })
}

fn creer(banc: &Banc, vers: &str, places: bool) -> Fiche {
    let Reponse::CreerVideo(creee) = banc.ok(demande(banc, vers, places)) else { unreachable!() };
    banc.fiche(&creee.video)
}

fn dedans(banc: &Banc, dossier: &str) -> Vec<String> {
    let mut noms: Vec<_> = fs::read_dir(banc.chemin(dossier)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    noms.sort();
    noms
}

const PLACES: [&str; 6] = ["1 Script", "2 Images", "3 Clips", "4 Voix et sons", "5 Montage", "6 Publication"];

#[test]
fn elle_nait_dans_le_dossier_designe_avec_ses_places_si_on_les_demande() {
    let banc = Banc::pret();
    fs::create_dir_all(banc.chemin("videos/2026/hiver")).unwrap();
    let nue = creer(&banc, "videos/2026/hiver", false);
    assert_eq!((nue.dossier.as_str(), nue.pieces[&Role::Script].chemin.as_str()), ("2026/hiver/Le lac", "2026/hiver/Le lac/script.txt"));
    assert_eq!(dedans(&banc, "videos/2026/hiver/Le lac"), ["script.txt"]);
    // Le nom est pris dans ce dossier-là, pas dans les autres.
    let rangee = creer(&banc, "videos/2026/hiver", true);
    assert_eq!((rangee.dossier.as_str(), rangee.pieces[&Role::Script].chemin.as_str()), ("2026/hiver/Le lac 2", "2026/hiver/Le lac 2/1 Script/script.txt"));
    assert_eq!(dedans(&banc, "videos/2026/hiver/Le lac 2"), PLACES);
    assert_eq!(creer(&banc, "videos", false).dossier, "Le lac");
}

#[test]
fn le_film_qu_on_y_pose_est_le_sien() {
    let banc = Banc::pret();
    fs::create_dir_all(banc.chemin("videos/2026")).unwrap();
    let fiche = creer(&banc, "videos/2026", true);
    fs::write(banc.chemin("videos/2026/Le lac/5 Montage/film.mp4"), "x").unwrap();
    banc.relire();
    assert_eq!(banc.videos().len(), 1);
    assert_eq!(banc.fiche(&fiche.id).pieces[&Role::Regarder].chemin, "2026/Le lac/5 Montage/film.mp4");
}

#[test]
fn la_ou_regie_ne_lirait_rien_elle_est_refusee_et_rien_n_est_cree() {
    let banc = Banc::pret();
    for dossier in ["Regie/Bibliothèque", "videos/.cache", "videos/a/b/c/d/e/f", "videos/Montage.app"] {
        fs::create_dir_all(banc.chemin(dossier)).unwrap();
    }
    creer(&banc, "videos", true);
    let avant = (banc.photo("videos"), banc.photo("Regie"));
    // Dans une autre vidéo, elle en serait un morceau.
    let attendus = [("videos/.cache", CodeErreur::DemandeInvalide), ("videos/a/b/c/d/e/f", CodeErreur::DemandeInvalide), ("videos/Montage.app", CodeErreur::DemandeInvalide), ("videos/Le lac", CodeErreur::DemandeInvalide), ("videos/Le lac/2 Images", CodeErreur::DemandeInvalide), ("Regie/Données de Régie", CodeErreur::DemandeInvalide), ("Regie/Bibliothèque", CodeErreur::DemandeInvalide), ("", CodeErreur::DemandeInvalide)];
    for (vers, attendu) in attendus {
        assert_eq!(code(banc.agir(demande(&banc, vers, false))), attendu, "{vers}");
    }
    let mut jamais_designe = demande(&banc, "videos", false);
    jamais_designe["lieu"] = json!(banc.chemin("videos/a"));
    assert_eq!(code(banc.agir(jamais_designe)), CodeErreur::HorsLimites);
    assert_eq!((banc.photo("videos"), banc.photo("Regie")), avant);
}

/// Un projet que Régie ne connaît pas : elle le suit désormais, avec ce qu'il contenait déjà.
#[test]
fn dans_un_dossier_inconnu_regie_se_met_a_le_suivre() {
    let banc = Banc::pret();
    fs::create_dir_all(banc.chemin("projet/ancienne")).unwrap();
    fs::write(banc.chemin("projet/ancienne/film.mp4"), "x").unwrap();
    let fiche = creer(&banc, "projet", true);
    assert_eq!(dedans(&banc, "projet/Le lac"), PLACES);
    let source = banc.sources().into_iter().find(|s| s.id == fiche.source).unwrap();
    assert_eq!((source.nom.as_str(), source.decoupe), ("projet", regie_formats::Decoupe::Dossier));
    banc.relire();
    let mut titres: Vec<_> = banc.videos().into_iter().map(|v| v.titre).collect();
    titres.sort();
    assert_eq!(titres, ["Le lac", "ancienne"]);
    // La suivante va dans la même source, et chacune s'annule à part.
    assert_eq!(creer(&banc, "projet", false).source, fiche.source);
    assert_eq!(banc.sources().len(), 2);
}

#[test]
fn dans_le_dossier_de_regie_c_est_mes_videos() {
    let banc = Banc::pret();
    creer(&banc, "videos", false);
    let premiere = demande(&banc, "videos", false);
    banc.ok(json!({ "type": "creer_video", "titre": "La mer", "liste": premiere["liste"], "idee": null, "accroche": null, "source": null }));
    fs::create_dir(banc.chemin("Regie/Mes vidéos/Série")).unwrap();
    assert_eq!(creer(&banc, "Regie/Mes vidéos/Série", true).dossier, "Série/Le lac");
}

#[cfg(unix)]
#[test]
fn un_dossier_ou_rien_ne_s_ecrit_n_est_pas_suivi() {
    use std::os::unix::fs::PermissionsExt;
    let banc = Banc::pret();
    fs::create_dir_all(banc.chemin("projet/rushs")).unwrap();
    let demande = demande(&banc, "projet", false);
    let suivis = || banc.demarrage().atelier.unwrap().fiche.sources;
    let avant = suivis();
    fs::set_permissions(banc.chemin("projet"), fs::Permissions::from_mode(0o555)).unwrap();
    let refusee = banc.agir(demande).is_err();
    fs::set_permissions(banc.chemin("projet"), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(refusee);
    assert_eq!(suivis(), avant);
}
