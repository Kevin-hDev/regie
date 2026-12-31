//! Relever un dossier, proposer, ajouter.
use super::fabrique::chemin_de;
use super::*;
use regie_formats::{CodeErreur, Depot, Role};

fn titres(banc: &Banc) -> Vec<String> {
    banc.fiches().into_keys().collect()
}

#[test]
fn un_dossier_de_sous_dossiers_se_lit_par_dossier_et_rien_n_est_ecrit_avant_l_ajout() {
    let banc = Banc::sans_source();
    banc.poser("tout/2026-12-01-le-lac/export-v1.mp4", "a", 1);
    banc.poser("tout/2026-12-01-le-lac/film FINAL.mp4", "b", 0);
    banc.poser("tout/2026-12-01-le-lac/miniature.png", "i", 0);
    banc.poser("tout/2026-12-01-le-lac/voix-off.txt", "t", 0);
    banc.poser("tout/2026-12-01-le-lac/Légende.md", "l", 0);
    banc.poser("tout/2026-12-01-le-lac/notes.md", "n", 0);
    banc.poser("tout/la_ville/brut.mov", "c", 0);
    banc.poser("tout/en vrac.mp4", "d", 0);
    banc.poser("tout/sans video/notes.txt", "n", 0);
    let avant = (banc.photo("Regie"), banc.photo("tout"));
    let p = banc.examiner("tout", None);
    assert_eq!((p.decoupe, p.laisses, p.tronque, p.nom.as_str()), (Decoupe::Dossier, 1, false, "tout"));
    assert_eq!(p.videos.iter().map(|v| (v.titre.as_str(), v.fichiers)).collect::<Vec<_>>(), [("le lac", 6), ("la ville", 1)]);
    let attendu = [(Role::Regarder, "film FINAL.mp4"), (Role::Finale, "film FINAL.mp4"), (Role::Couverture, "miniature.png"), (Role::Script, "voix-off.txt"), (Role::Legende, "Légende.md")];
    assert_eq!(p.videos[0].pieces, attendu.map(|(r, n)| (r, n.to_owned())).into());
    // Corrigée par l'utilisateur : une vidéo par fichier, rien de côté.
    let corrigee = banc.examiner("tout", Some("fichier"));
    assert_eq!((corrigee.videos.len(), corrigee.laisses), (4, 0));
    assert_eq!((banc.photo("Regie"), banc.photo("tout")), avant);

    let bilan = banc.ajouter("tout", "dossier");
    assert_eq!((bilan.ajoutees, bilan.introuvables), (2, 0));
    assert_eq!(titres(&banc), ["la ville", "le lac"]);
    assert!(banc.fiches().values().all(|f| f.etape == Etape::ATrier && f.revision == 1));
    assert_eq!(banc.photo("tout"), avant.1);
}

#[test]
fn un_dossier_en_vrac_se_lit_par_fichier() {
    let banc = Banc::sans_source();
    for nom in ["IMG_1.MOV", "20261224 noël.mp4", "musique.mp3", "2026/clip.webm"] {
        banc.poser(&format!("vrac/{nom}"), nom, 0);
    }
    let p = banc.examiner("vrac", None);
    assert_eq!((p.decoupe, p.videos.len(), p.laisses), (Decoupe::Fichier, 3, 1));
    assert!(p.videos.iter().any(|v| v.pieces[&Role::Regarder] == "2026/clip.webm"));
    banc.ajouter("vrac", "fichier");
    let fiches = banc.fiches();
    assert_eq!(fiches.keys().collect::<Vec<_>>(), ["IMG 1", "clip", "noël"]);
    assert_eq!((fiches["clip"].dossier.as_str(), chemin_de(&fiches["clip"], Role::Regarder)), ("2026", Some("2026/clip.webm")));
    assert_eq!(fiches["IMG 1"].dossier, "");
    // Sans aucune vidéo, les sons sont ce qu'on suit : un podcast.
    (1..4).for_each(|i| banc.poser(&format!("podcast/épisode-{i}.mp3"), i.to_string(), 0));
    let p = banc.examiner("podcast", None);
    assert_eq!((p.decoupe, p.videos.len(), p.laisses), (Decoupe::Fichier, 3, 0));
    assert_eq!(p.videos[0].titre, "épisode 1");
}

#[test]
fn la_regle_d_office_suit_la_majorite() {
    let banc = Banc::sans_source();
    // Un seul sous-dossier qui en a beaucoup : c'est du rangement, pas une vidéo.
    (0..30).for_each(|i| banc.poser(&format!("annee/2026/{i}.mp4"), "x", 0));
    assert_eq!(banc.examiner("annee", None).decoupe, Decoupe::Fichier);
    // Dix exports d'une même vidéo : un dossier par vidéo, la plus récente à regarder.
    (0..10).for_each(|i| banc.poser(&format!("exports/film/v{i}.mp4"), "x", if i == 4 { 99 } else { i }));
    let p = banc.examiner("exports", None);
    assert_eq!((p.decoupe, p.videos.len()), (Decoupe::Dossier, 1));
    assert_eq!(p.videos[0].pieces, [(Role::Regarder, "v4.mp4".to_owned())].into());
    // Moitié-moitié : par fichier, qui ne laisse rien de côté.
    banc.poser("moitie/a/a.mp4", "x", 0);
    banc.poser("moitie/b.mp4", "x", 0);
    assert_eq!(banc.examiner("moitie", None).decoupe, Decoupe::Fichier);
}

#[test]
fn chaque_facon_de_ranger_donne_ses_videos() {
    let banc = Banc::sans_source();
    let poser = |racine: &str, chemins: &[&str]| chemins.iter().for_each(|c| banc.poser(&format!("{racine}/{c}"), *c, 0));
    let lue = |racine: &str| {
        let p = banc.examiner(racine, None);
        (p.decoupe, p.videos.iter().map(|v| v.dossier.clone()).collect::<Vec<_>>(), p.laisses)
    };
    for theme in ["Cuisine", "Voyage"] {
        poser("themes", &["une", "deux", "trois"].map(|v| format!("{theme}/{v}/export.mp4")).each_ref().map(String::as_str));
        poser("mois", &["une", "deux", "trois"].map(|v| format!("2026-{}/{v}.mp4", if theme == "Cuisine" { 10 } else { 11 })).each_ref().map(String::as_str));
    }
    assert_eq!(lue("themes"), (Decoupe::Dossier, ["Cuisine/deux", "Cuisine/trois", "Cuisine/une", "Voyage/deux", "Voyage/trois", "Voyage/une"].map(String::from).into(), 0));
    let (decoupe, videos, laisses) = lue("mois");
    assert_eq!((decoupe, videos.len(), laisses), (Decoupe::Fichier, 6, 0));

    // Rangé par sorte de fichier : les vidéos finies, chacune avec son image et son texte ; les rushs restent de côté.
    poser("sortes", &["Rushs/lac.mp4", "Rushs/velo.mp4", "Exports/lac.mp4", "Exports/velo.mp4", "Miniatures/lac.jpg", "Scripts/lac.txt", "Musiques/m.mp3"]);
    let p = banc.examiner("sortes", None);
    assert_eq!((p.decoupe, p.laisses, p.videos.iter().map(|v| v.titre.as_str()).collect::<Vec<_>>()), (Decoupe::Fichier, 3, vec!["lac", "velo"]));
    let attendu = [(Role::Regarder, "Exports/lac.mp4"), (Role::Couverture, "Miniatures/lac.jpg"), (Role::Script, "Scripts/lac.txt")];
    assert_eq!(p.videos[0].pieces, attendu.map(|(r, n)| (r, n.to_owned())).into());

    // En vrac, ce qui porte le nom d'une vidéo va avec elle ; une relecture prend aussi ce qui arrive après.
    poser("vrac", &["lac.mp4", "lac.jpg", "lac légende.txt", "vélo.mp4", "notes.txt"]);
    banc.ajouter("vrac", "fichier");
    let pieces = |titre: &str| banc.fiches()[titre].pieces.iter().map(|(r, p)| (*r, p.chemin.clone())).collect::<Vec<_>>();
    assert_eq!(pieces("lac"), [(Role::Regarder, "lac.mp4"), (Role::Couverture, "lac.jpg"), (Role::Legende, "lac légende.txt")].map(|(r, n)| (r, n.to_owned())));
    poser("vrac", &["vélo.png"]);
    assert_eq!(banc.relire().ajoutees, 0);
    assert_eq!(pieces("vélo"), [(Role::Regarder, "vélo.mp4"), (Role::Couverture, "vélo.png")].map(|(r, n)| (r, n.to_owned())));
}

#[test]
fn un_dossier_laisse_dehors_l_est_avec_tout_ce_qu_il_contient() {
    for (decoupe, attendues) in [("dossier", vec!["lac", "vélo"]), ("fichier", vec!["publication", "velo"])] {
        let banc = Banc::sans_source();
        for chemin in ["prod/lac/publication/publication.mp4", "prod/vélo/publication/velo.mp4", "tmp/a/x.mp4", "tmp/b/c/y.mp4", "tmporaire/z.mp4"] {
            banc.poser(&format!("s/{chemin}"), chemin, 0);
        }
        let lieu = banc.autoriser("s");
        banc.ok(json!({ "type": "ajouter_source", "lieu": lieu, "nom": "s", "decoupe": decoupe, "ignores": ["tmp", "tmporaire"] }));
        assert_eq!(titres(&banc), attendues);
        // Ce qui s'y ajoute plus tard reste dehors aussi.
        banc.poser("s/tmp/neuf/n.mp4", "n", 0);
        banc.poser("s/prod/neuf/n.mp4", "m", 0);
        assert_eq!(banc.relire().ajoutees, 1);
    }
}

#[test]
fn un_dossier_de_video_range_plus_bas_se_suit_quand_on_le_renomme() {
    let banc = Banc::sans_source();
    for chemin in ["Cuisine/tarte/film.mp4", "Cuisine/tarte/script.txt", "Cuisine/soupe/film.mp4", "Voyage/lac/film.mp4"] {
        banc.poser(&format!("s/{chemin}"), chemin, 0);
    }
    assert_eq!(banc.ajouter("s", "dossier").ajoutees, 3);
    std::fs::rename(banc.chemin("s/Cuisine/tarte"), banc.chemin("s/Voyage/tarte aux pommes")).unwrap();
    let bilan = banc.relire();
    assert_eq!((bilan.ajoutees, bilan.introuvables), (0, 0));
    let tarte = &banc.fiches()["tarte"];
    assert_eq!((tarte.dossier.as_str(), chemin_de(tarte, Role::Script)), ("Voyage/tarte aux pommes", Some("Voyage/tarte aux pommes/script.txt")));
    assert_eq!(banc.fiches().len(), 3);
}

#[test]
fn ce_qui_est_cache_les_paquets_et_un_atelier_ne_se_relevent_pas() {
    let banc = Banc::sans_source();
    banc.poser("perso2/vu.mp4", "x", 0);
    for ecarte in [".cache/a.mp4", ".cache.mp4", "node_modules/m/a.mp4", "Photos.photoslibrary/originals/a.mp4", "Montage.fcpbundle/a.mov", "Autre/atelier.json", "Autre/Videos/a.mp4"] {
        banc.poser(&format!("perso2/{ecarte}"), "x", 0);
    }
    let p = banc.examiner("perso2", Some("fichier"));
    assert_eq!(p.videos.iter().map(|v| v.titre.as_str()).collect::<Vec<_>>(), ["vu"]);
    // Le dossier de Régie lui-même n'est pas une source ; son `Videos/` en est une.
    let atelier = banc.autoriser("Regie");
    assert_eq!(code(banc.agir(json!({ "type": "examiner_source", "lieu": atelier, "decoupe": null }))), CodeErreur::DemandeInvalide);
    banc.poser("Regie/Videos/b.mp4", "x", 0);
    assert_eq!(banc.examiner("Regie/Videos", None).videos.len(), 1);
}

#[test]
fn un_atelier_place_dans_une_source_ne_se_mele_pas_a_elle() {
    let banc = Banc::sans_source();
    banc.poser("a.mp4", "x", 0);
    banc.poser("Regie/Videos/b.mp4", "y", 0);
    assert_eq!(banc.ajouter("", "fichier").ajoutees, 1);
    // `Videos/` est dedans, mais le relevé n'y entre pas : elle peut être une source à part.
    assert_eq!(banc.ajouter("Regie/Videos", "fichier").ajoutees, 1);
    assert_eq!(banc.relire().ajoutees, 0);
    assert_eq!(titres(&banc), ["a", "b"]);
}

#[cfg(unix)]
#[test]
fn un_lien_vers_l_exterieur_ou_en_boucle_n_est_pas_suivi() {
    use std::os::unix::fs::symlink;
    let banc = Banc::sans_source();
    banc.poser("s/v/film.mp4", "x", 0);
    banc.poser("dehors/secret.mp4", "x", 0);
    symlink(banc.chemin("dehors"), banc.chemin("s/v/sortie")).unwrap();
    symlink(banc.chemin("dehors/secret.mp4"), banc.chemin("s/v/lien.mp4")).unwrap();
    symlink(banc.chemin("s"), banc.chemin("s/v/boucle")).unwrap();
    let p = banc.examiner("s", None);
    assert_eq!((p.videos.len(), p.videos[0].fichiers, p.tronque), (1, 1, false));
}

#[test]
fn deux_sources_ne_se_recouvrent_pas() {
    let banc = Banc::sans_source();
    banc.poser("a/b/c/film.mp4", "x", 0);
    banc.ajouter("a/b", "fichier");
    for lieu in ["a", "a/b", "a/b/c"] {
        assert_eq!(banc.tenter_ajout(lieu, "fichier").unwrap_err().code, CodeErreur::DemandeInvalide, "{lieu}");
        let lieu = banc.autoriser(lieu);
        assert_eq!(code(banc.agir(json!({ "type": "examiner_source", "lieu": lieu, "decoupe": null }))), CodeErreur::DemandeInvalide);
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(banc.chemin("a/b"), banc.chemin("autre-nom")).unwrap();
        assert_eq!(banc.tenter_ajout("autre-nom", "fichier").unwrap_err().code, CodeErreur::DemandeInvalide);
    }
    assert_eq!(banc.sources().len(), 1);
}

#[test]
fn un_dossier_jamais_choisi_ou_disparu_est_refuse() {
    let banc = Banc::sans_source();
    banc.poser("s/a.mp4", "x", 0);
    let lieu = banc.chemin("s").display().to_string();
    for demande in [
        json!({ "type": "examiner_source", "lieu": lieu, "decoupe": null }),
        json!({ "type": "ajouter_source", "lieu": lieu, "nom": "s", "decoupe": "fichier" }),
        json!({ "type": "examiner_depot", "lieux": [lieu] }),
        json!({ "type": "copier_dans_atelier", "lieux": [lieu] }),
    ] {
        assert_eq!(code(banc.agir(demande)), CodeErreur::HorsLimites);
    }
    let absent = banc.autoriser("absent");
    assert_eq!(code(banc.agir(json!({ "type": "examiner_source", "lieu": absent, "decoupe": null }))), CodeErreur::SourceAbsente);
}

#[cfg(unix)]
#[test]
fn un_acces_refuse_dit_ou_l_autoriser() {
    use std::os::unix::fs::PermissionsExt;
    let banc = Banc::sans_source();
    banc.poser("ferme/a.mp4", "x", 0);
    let droits = |mode| fs::set_permissions(banc.chemin("ferme"), fs::Permissions::from_mode(mode)).unwrap();
    droits(0o000);
    let lieu = banc.autoriser("ferme");
    let refus = banc.agir(json!({ "type": "examiner_source", "lieu": lieu, "decoupe": null })).unwrap_err();
    droits(0o755);
    assert_eq!(refus.code, CodeErreur::Disque);
    assert!(refus.message.contains(if cfg!(target_os = "macos") { "Réglages Système" } else { "droits" }), "{}", refus.message);
}

#[test]
fn l_ajout_s_annule_d_un_bloc() {
    let banc = Banc::sans_source();
    (0..300).for_each(|i| banc.poser(&format!("s/v{i}/film.mp4"), i.to_string(), 0));
    assert_eq!(banc.ajouter("s", "dossier").ajoutees, 300);
    assert_eq!(banc.historique(), ["Dossier de vidéos ajouté"]);
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert!(banc.fiches().is_empty() && banc.sources().is_empty());
    // Et il peut être ajouté à nouveau.
    assert_eq!(banc.ajouter("s", "dossier").ajoutees, 300);
}

#[test]
fn un_depot_dit_ou_tombe_chaque_fichier() {
    let banc = Banc::sans_source();
    banc.poser("s/v/film.mp4", "x", 0);
    banc.poser("s/v/film.txt", "x", 0);
    banc.poser("ailleurs/photo.HEIC", "x", 0);
    banc.ajouter("s", "dossier");
    banc.poser("s/neuf/film.mp4", "x", 0);
    let id = banc.fiches()["v"].id.clone();
    let lieux = ["s/v/film.mp4", "s/v/film.txt", "s/neuf/film.mp4", "ailleurs", "ailleurs/photo.HEIC"].map(|l| banc.autoriser(l));
    let Reponse::ExaminerDepot(trouves) = banc.ok(json!({ "type": "examiner_depot", "lieux": lieux })) else { unreachable!() };
    let attendu = json!([
        { "type": "connu", "nom": "film.mp4", "video": id }, { "type": "connu", "nom": "film.txt", "video": id }, { "type": "connu", "nom": "film.mp4", "video": null },
        { "type": "dossier", "nom": "ailleurs", "lieu": lieux[3] }, { "type": "ailleurs", "nom": "photo.HEIC", "lieu": lieux[4], "dossier": lieux[3], "genre": "image", "octets": 1 },
    ]);
    assert_eq!(serde_json::to_value(trouves).unwrap(), attendu);
}

#[test]
fn le_dossier_d_un_fichier_d_ailleurs_s_ajoute_et_mille_fichiers_tiennent() {
    let banc = Banc::sans_source();
    let deposer = |lieux: Vec<PathBuf>| {
        let lieux = banc.regie.autoriser(&lieux).unwrap();
        let Reponse::ExaminerDepot(trouves) = banc.ok(json!({ "type": "examiner_depot", "lieux": lieux })) else { unreachable!() };
        (lieux, trouves)
    };
    (0..1000).for_each(|i| banc.poser(&format!("camera/{i}.mp4"), "x", 0));
    let lot = |de: usize| (de..de + 500).map(|i| banc.chemin(&format!("camera/{i}.mp4"))).collect::<Vec<_>>();
    let (premiers, _) = deposer(lot(0));
    let (_, trouves) = deposer(lot(500));
    let Depot::Ailleurs { dossier, .. } = &trouves[0] else { unreachable!() };
    banc.ok(json!({ "type": "examiner_depot", "lieux": premiers }));
    let Reponse::AjouterSource(bilan) = banc.ok(json!({ "type": "ajouter_source", "lieu": dossier, "nom": "camera", "decoupe": "fichier" })) else { unreachable!() };
    assert_eq!(bilan.ajoutees, 1000);
}

/// Un disque accepte des noms qu'aucun écran ne laisserait saisir : leurs fiches se relisent quand même.
#[cfg(unix)]
#[test]
fn les_noms_les_plus_etranges_d_un_disque_font_des_fiches_qui_se_relisent() {
    let mut banc = Banc::sans_source();
    let profond = [&"d".repeat(250), "/", &"é".repeat(125), "/", &"🎬".repeat(60)].concat();
    let noms = [" .mp4".to_owned(), "\n\t.mp4".into(), "---.mp4".into(), format!("{}.mp4", "x".repeat(251)), format!("{}.mp4", "é".repeat(125)), format!("{profond}/film.mp4")];
    noms.iter().enumerate().for_each(|(i, nom)| banc.poser(&format!("vrac/{nom}"), nom, i as u64));
    assert_eq!(banc.ajouter("vrac", "fichier").ajoutees as usize, noms.len());
    banc.poser(&format!("ranges/{}/film.mp4", " ".repeat(255)), "blanc", 1);
    assert_eq!(banc.ajouter("ranges", "dossier").ajoutees, 1);
    banc.relancer();
    let Reponse::Demarrage(vu) = banc.ok(json!({ "type": "demarrage" })) else { unreachable!() };
    assert_eq!((vu.illisibles.len(), banc.videos().len()), (0, noms.len() + 1));
}
