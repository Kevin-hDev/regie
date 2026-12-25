//! Mesures, affiches, adresses : ce que `videos` et `video` disent d'un vrai fichier.
use super::fabrique::vieillir;
use super::plateau::*;
use super::*;
use regie_formats::{CodeErreur, EtatFichier, Evenement, Role};
use std::collections::BTreeSet;

fn avec_films() -> Banc {
    let banc = Banc::avec(programmes());
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.poser("clips/lac/script.txt", "Le lac", 1);
    banc
}

#[test]
fn les_mesures_et_l_affiche_arrivent_puis_restent_d_un_lancement_a_l_autre() {
    let mut banc = avec_films();
    banc.poser("clips/tour/debout.mp4", media("debout.mp4"), 1);
    banc.poser("clips/podcast/son.m4a", media("son.m4a"), 1);
    banc.ajouter("clips", "dossier");
    let recu = banc.ecouter();
    // La première réponse n'attend rien.
    let premiere = banc.vue("lac");
    assert_eq!((premiere.fichier, premiere.mesures, premiere.affiche), (EtatFichier::Present, None, None));
    let lac = banc.vue_annoncee(&recu, "lac", |v| v.affiche.is_some());
    let mesures = lac.mesures.unwrap();
    assert_eq!((mesures.largeur, mesures.hauteur, mesures.images_par_s, mesures.codec_video.as_deref(), mesures.codec_son.as_deref()), (Some(320), Some(180), Some(25.0), Some("h264"), Some("aac")));
    assert!((mesures.duree_s - 2.0).abs() < 0.2);
    let debout = banc.vue_quand("tour", |v| v.affiche.is_some()).mesures.unwrap();
    assert_eq!((debout.largeur, debout.hauteur), (Some(180), Some(320)));
    let podcast = banc.vue_quand("podcast", |v| v.mesures.is_some());
    assert_eq!((podcast.affiche, podcast.mesures.unwrap().largeur), (None, None));
    banc.au_calme();
    let annonces: Vec<_> = recu.try_iter().filter(|e| matches!(e, Evenement::Videos { .. })).collect();
    assert!(annonces.len() <= 4, "{annonces:?}");

    let affiche = banc.regie.media(&lac.affiche.unwrap()).unwrap();
    assert!(affiche.starts_with(banc.chemin("ordi/cache")) && affiche.extension().unwrap() == "jpg");
    // Une vidéo debout donne une affiche debout.
    let haute = banc.regie.media(&banc.vue("tour").affiche.unwrap()).unwrap();
    assert!(fs::read(&haute).unwrap().starts_with(&[0xFF, 0xD8]));

    banc.relancer();
    // Rouverte sans FFmpeg : tout est connu, rien n'est à refaire.
    let lac = banc.vue("lac");
    assert!(lac.mesures.is_some() && lac.affiche.is_some() && banc.travaux().is_empty());
}

#[test]
fn un_fichier_refait_est_mesure_a_nouveau_et_un_cache_efface_se_refait() {
    let banc = avec_films();
    banc.ajouter("clips", "dossier");
    let avant = banc.vue_quand("lac", |v| v.affiche.is_some());
    for entree in fs::read_dir(banc.chemin("ordi/cache")).unwrap() {
        fs::remove_file(entree.unwrap().path()).unwrap();
    }
    assert!(banc.regie.media(&avant.affiche.unwrap()).is_err());
    banc.vue_quand("lac", |v| v.affiche.is_some());
    banc.poser("clips/lac/film.mp4", media("debout.mp4"), 2);
    assert_eq!(banc.vue("lac").mesures, None);
    assert_eq!(banc.vue_quand("lac", |v| v.mesures.is_some()).mesures.unwrap().largeur, Some(180));
}

#[test]
fn la_couverture_designee_sert_d_affiche() {
    let banc = avec_films();
    banc.poser("clips/lac/couverture.jpg", media("couverture.jpg"), 1);
    banc.ajouter("clips", "dossier");
    let vue = banc.vue_quand("lac", |v| v.mesures.is_some());
    assert_eq!(banc.regie.media(&vue.affiche.unwrap()).unwrap(), banc.chemin("clips/lac/couverture.jpg"));
    banc.au_calme();
    assert!(!banc.chemin("ordi/cache").exists() || fs::read_dir(banc.chemin("ordi/cache")).unwrap().count() == 0);
}

#[test]
fn un_faux_mp4_et_un_nom_qui_commence_par_un_tiret_ne_genent_personne() {
    let banc = Banc::avec(programmes());
    banc.poser("clips/faux/-notes.mp4", "ceci est un texte", 1);
    banc.poser("clips/tiret/-i.mp4", media("film.mp4"), 1);
    banc.ajouter("clips", "dossier");
    banc.vue_quand("tiret", |v| v.affiche.is_some());
    banc.au_calme();
    let faux = banc.vue("faux");
    assert_eq!((faux.fichier, faux.mesures, faux.affiche), (EtatFichier::Present, None, None));
    // Il n'est pas remesuré à chaque affichage de la liste.
    let travaux = banc.travaux().len();
    banc.videos();
    assert_eq!(banc.travaux().len(), travaux);
    let copie = banc.preparer("faux", "faux/-notes.mp4").unwrap();
    assert!(matches!(banc.fin(&copie.id), regie_formats::EtatTravail::Echec { message } if message.contains("ne se lit pas")));
}

#[test]
fn une_video_en_cours_d_export_n_est_ni_mesuree_ni_gardee_fausse() {
    let banc = Banc::avec(programmes());
    let entier = media("film.mp4");
    let chemin = banc.chemin("clips/lac/film.mp4");
    // Le début d'un export : FFprobe n'y lit rien, et le fichier vient de bouger.
    fs::create_dir_all(chemin.parent().unwrap()).unwrap();
    fs::write(&chemin, &entier[..entier.len() / 3]).unwrap();
    banc.ajouter("clips", "dossier");
    let vue = banc.vue_quand("lac", |v| v.fichier == EtatFichier::EnEcriture);
    assert_eq!((vue.mesures, vue.affiche), (None, None));
    // Il grossit encore : toujours rien de mesuré.
    fs::write(&chemin, &entier[..entier.len() / 2]).unwrap();
    assert_eq!(banc.vue("lac").fichier, EtatFichier::EnEcriture);
    // Fini : les nouveaux regards le voient tout seuls.
    let recu = banc.ecouter();
    fs::write(&chemin, &entier).unwrap();
    let vue = banc.vue_annoncee(&recu, "lac", |v| v.fichier == EtatFichier::Present && v.affiche.is_some());
    assert!((vue.mesures.unwrap().duree_s - 2.0).abs() < 0.2);
}

#[test]
#[cfg(target_os = "macos")]
fn un_fichier_reste_en_ligne_n_est_jamais_ouvert() {
    let banc = avec_films();
    let chemin = banc.chemin("clips/lac/film.mp4");
    let en_ligne = |oui: bool| assert!(std::process::Command::new("/usr/bin/chflags").arg(if oui { "nodump" } else { "dump" }).arg(&chemin).status().unwrap().success());
    en_ligne(true);
    banc.ajouter("clips", "dossier");
    let vue = banc.vue("lac");
    assert_eq!((vue.fichier, vue.mesures, vue.affiche), (EtatFichier::DansLeNuage, None, None));
    assert!(banc.travaux().is_empty());
    assert_eq!(banc.fiche(&vue.id).pieces[&Role::Regarder].repere.bouts, "");
    assert_eq!(banc.detail("lac").fichiers.iter().find(|f| f.nom == "film.mp4").unwrap().adresse, None);
    assert_eq!(banc.preparer("lac", "lac/film.mp4").unwrap_err().code, CodeErreur::FichierIllisible);
    // Une adresse donnée avant qu'il reparte en ligne ne sert plus non plus.
    en_ligne(false);
    let adresse = banc.detail("lac").fichiers.iter().find_map(|f| f.adresse.clone()).unwrap();
    assert!(banc.regie.media(&adresse).is_ok());
    en_ligne(true);
    assert!(banc.regie.media(&adresse).is_err());
    en_ligne(false);
}

#[test]
fn chaque_etat_se_dit_et_rien_ne_bloque_sans_programmes() {
    let banc = Banc::sans_source();
    for nom in ["present", "parti", "vide"] {
        banc.poser(&format!("clips/{nom}/f.mp4"), nom, 1);
    }
    banc.ajouter("clips", "dossier");
    fs::remove_file(banc.chemin("clips/parti/f.mp4")).unwrap();
    let vide = banc.vue("vide").id;
    fs::remove_file(banc.chemin("clips/vide/f.mp4")).unwrap();
    banc.ok(json!({ "type": "designer", "video": vide, "role": "regarder", "chemin": null }));
    let etat = |titre: &str| banc.vue(titre).fichier;
    assert_eq!(["present", "parti", "vide"].map(etat), [EtatFichier::Present, EtatFichier::Introuvable, EtatFichier::Aucun]);
    assert!(banc.travaux().is_empty());
    let erreur = banc.preparer("present", "present/f.mp4").unwrap_err();
    assert!(erreur.code == CodeErreur::ProgrammeAbsent && erreur.message.contains("FFmpeg"));
    fs::rename(banc.chemin("clips"), banc.chemin("ailleurs")).unwrap();
    assert_eq!(["present", "parti", "vide"].map(etat), [EtatFichier::SourceAbsente, EtatFichier::SourceAbsente, EtatFichier::Aucun]);
    assert_eq!(banc.detail("present").fichiers, []);
}

#[test]
fn une_adresse_reste_la_meme_et_n_ouvre_que_son_fichier() {
    let banc = Banc::sans_source();
    banc.poser("clips/lac/film.mp4", "film", 1);
    banc.poser("clips/lac/autre.mp4", "autre", 0);
    banc.poser("prive/secret.mp4", "secret", 1);
    banc.ajouter("clips", "dossier");
    let adresses = || banc.detail("lac").fichiers.into_iter().map(|f| f.adresse.unwrap()).collect::<Vec<_>>();
    let avant = adresses();
    assert_eq!(avant, adresses());
    assert_eq!(avant.iter().collect::<BTreeSet<_>>().len(), 2);
    let film = &avant[0];
    assert_eq!(banc.regie.media(film).unwrap(), banc.chemin("clips/lac/film.mp4"));
    let inventee = format!("m/{}", "0".repeat(32));
    for fausse in [inventee.as_str(), "", "m/", "m/../../etc/passwd", film.trim_start_matches("m/"), &film[..film.len() - 1]] {
        assert_eq!(banc.regie.media(fausse).unwrap_err().code, CodeErreur::Introuvable, "{fausse}");
    }
    // Remplacé par un lien vers l'extérieur : l'adresse déjà donnée ne le suit pas.
    let chemin = banc.chemin("clips/lac/film.mp4");
    fs::remove_file(&chemin).unwrap();
    assert!(banc.regie.media(film).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(banc.chemin("prive/secret.mp4"), &chemin).unwrap();
        assert!(banc.regie.media(film).is_err());
        assert_eq!(banc.vue("lac").fichier, EtatFichier::Introuvable);
        assert_eq!(code(banc.agir(json!({ "type": "preparer_lecture", "video": banc.vue("lac").id, "chemin": "lac/film.mp4" }))), CodeErreur::HorsLimites);
        fs::remove_file(&chemin).unwrap();
    }
    fs::write(&chemin, "revenu").unwrap();
    vieillir(&chemin, 3);
    // Tout son dossier remplacé par un lien : pareil.
    #[cfg(unix)]
    {
        banc.poser("prive/film.mp4", "secret", 1);
        fs::rename(banc.chemin("clips/lac"), banc.chemin("clips/cote")).unwrap();
        std::os::unix::fs::symlink(banc.chemin("prive"), banc.chemin("clips/lac")).unwrap();
        assert!(chemin.is_file() && banc.regie.media(film).is_err());
        fs::remove_file(banc.chemin("clips/lac")).unwrap();
        fs::rename(banc.chemin("clips/cote"), banc.chemin("clips/lac")).unwrap();
    }
    assert_eq!(banc.regie.media(film).unwrap(), chemin);
}
