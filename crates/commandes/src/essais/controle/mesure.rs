//! La mesure : lancée une fois par version, arrêtable, et jamais de quoi dire « prête » quand elle manque.
use super::super::fabrique::vieillir;
use super::super::plateau::{ffmpeg_retenu, ffmpeg_sans_fin, script, vivant};
use super::*;
use regie_formats::{CodeErreur, EtatFichier, EtatTravail, Evenement, GenreTravail, Travail};

fn mesures(banc: &Banc) -> Vec<Travail> {
    banc.travaux().into_iter().filter(|t| t.genre == GenreTravail::Analyser).collect()
}

fn analyser(banc: &Banc, id: &Id) -> Result<Travail, Erreur> {
    match banc.agir(json!({ "type": "analyser", "video": id }))? {
        Reponse::Analyser(travail) => Ok(travail),
        autre => unreachable!("{autre:?}"),
    }
}

/// Même tout le reste jugé, rien ne la dit prête.
fn jamais_prete(banc: &Banc, id: &Id) {
    for (nom, verdict) in [("zones", "bon"), ("volume", "ecarte"), ("format", "ecarte"), ("duree", "ecarte"), ("couverture", "ecarte")] {
        drop(banc.juger(id, &sujet(nom), Some(verdict), None));
    }
    let controle = banc.detail("lac").controle.unwrap();
    assert!(controle.restent > 0 && controle.reseaux.iter().all(|r| r.restent > 0), "{controle:?}");
    assert_eq!(point(&controle, &Sujet::Volume).etat, EtatPoint::PasVerifie);
}

#[test]
fn ouvrir_ne_mesure_qu_une_fois_et_previent_pour_cette_video_seulement() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    // L'affiche s'annonce de la même façon : elle est finie d'abord.
    banc.vue("lac");
    banc.au_calme();
    let recu = banc.ecouter();
    assert_eq!(banc.mesuree().analyse, EtatAnalyse::Faite);
    (0..3).for_each(|_| drop(banc.mesuree()));
    let [mesure] = &mesures(&banc)[..] else { unreachable!() };
    assert_eq!((mesure.video.as_ref(), &mesure.etat), (Some(&id), &EtatTravail::Fini { adresse: None }));
    attendre("l'annonce", || recu.try_iter().any(|e| e == Evenement::Videos { videos: Some(vec![id.clone()]) }).then_some(()));
    // Redemandée, elle est déjà là : rien ne se relance.
    assert_eq!(analyser(&banc, &id).unwrap().etat, EtatTravail::Fini { adresse: None });
    assert_eq!(mesures(&banc).len(), 1);
    // Le même fichier, d'une autre date : une autre version.
    banc.au_calme();
    vieillir(&banc.chemin("clips/lac/lac.mp4"), 9);
    assert_eq!((banc.mesuree().analyse, mesures(&banc).len()), (EtatAnalyse::Faite, 2));
}

#[test]
fn arretee_elle_attend_qu_on_la_redemande() {
    let dossier = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(dossier.path());
    fs::write(&bloque, "").unwrap();
    let (banc, id) = finie(programmes, "sain.mp4");
    assert_eq!(banc.detail("lac").controle.unwrap().analyse, EtatAnalyse::EnCours);
    attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    // Pendant qu'elle tourne, la redemander rend le même travail.
    let mesure = mesures(&banc).remove(0);
    assert_eq!(analyser(&banc, &id).unwrap().id, mesure.id);
    jamais_prete(&banc, &id);
    banc.ok(json!({ "type": "arreter_travail", "travail": mesure.id }));
    assert_eq!(banc.fin(&mesure.id), EtatTravail::Arrete);
    assert!(!vivant(&numero));
    (0..3).for_each(|_| assert_eq!(banc.detail("lac").controle.unwrap().analyse, EtatAnalyse::AFaire));
    assert_eq!(mesures(&banc).len(), 1, "elle ne repart pas seule");
    jamais_prete(&banc, &id);

    // Redemandée, les écrans l'apprennent dès son départ, sans attendre sa fin.
    let recu = banc.ecouter();
    let relancee = analyser(&banc, &id).unwrap();
    attendre("l'annonce", || recu.try_iter().any(|e| e == Evenement::Videos { videos: Some(vec![id.clone()]) }).then_some(()));
    assert_eq!(banc.detail("lac").controle.unwrap().analyse, EtatAnalyse::EnCours);
    fs::remove_file(&bloque).unwrap();
    assert_eq!(banc.fin(&relancee.id), EtatTravail::Fini { adresse: None });
    assert_eq!(banc.regardee(&id).restent, 0);
}

#[test]
fn fermer_pendant_la_mesure_l_arrete_et_elle_reprend_a_l_ouverture_suivante() {
    let dossier = tempfile::tempdir().unwrap();
    let (sans_fin, numero) = ffmpeg_sans_fin(dossier.path());
    let (mut banc, id) = finie(sans_fin, "sain.mp4");
    banc.detail("lac");
    attendre("la mesure", || mesures(&banc).first().filter(|t| matches!(t.etat, EtatTravail::EnCours { .. })).map(drop));
    attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    banc.regie.fermer();
    assert!(!vivant(&numero));
    banc.regie = ouvrir_avec(banc.dossier.path(), "ordi", programmes());
    banc.ok(json!({ "type": "demarrage" }));
    assert_eq!(banc.regardee(&id).restent, 0);
}

#[test]
fn sans_ffmpeg_ou_ratee_elle_le_dit_et_la_video_n_est_pas_prete() {
    let dossier = tempfile::tempdir().unwrap();
    let ffprobe = programmes().ffprobe;
    let (banc, id) = finie(Programmes { ffmpeg: None, ffprobe: ffprobe.clone(), ..Default::default() }, "sain.mp4");
    assert_eq!(banc.mesuree().analyse, EtatAnalyse::Ratee);
    jamais_prete(&banc, &id);
    assert_eq!(analyser(&banc, &id).unwrap_err().code, CodeErreur::ProgrammeAbsent);
    let (banc, id) = finie(Programmes::default(), "sain.mp4");
    assert_eq!(banc.mesuree().analyse, EtatAnalyse::Ratee);
    jamais_prete(&banc, &id);

    // Un programme qui échoue, ou qui dit avoir réussi sans rien mesurer.
    for (i, lignes) in ["exit 1", "exit 0"].into_iter().enumerate() {
        let faux = script(&dossier.path().join(format!("ffmpeg{i}")), lignes);
        let (banc, id) = finie(Programmes { ffmpeg: Some(faux), ffprobe: ffprobe.clone(), ..Default::default() }, "sain.mp4");
        assert_eq!(banc.mesuree().analyse, EtatAnalyse::Ratee, "{lignes}");
        (0..3).for_each(|_| drop(banc.mesuree()));
        assert_eq!(mesures(&banc).len(), 1, "elle ne repart pas seule");
        assert!(matches!(mesures(&banc)[0].etat, EtatTravail::Echec { .. }));
        jamais_prete(&banc, &id);
        let relancee = analyser(&banc, &id).unwrap();
        assert!(matches!(banc.fin(&relancee.id), EtatTravail::Echec { .. }));
    }
}

/// Un export coupé en route dit encore, à son début, la durée de la vidéo entière.
#[test]
fn coupee_en_route_elle_ne_se_mesure_pas_a_moitie() {
    let dossier = tempfile::tempdir().unwrap();
    let chemin = dossier.path().join("entiere.mp4");
    fabriquer(&chemin, &format!("-i {} -c copy -movflags +faststart", films().join("sain.mp4").display()));
    let entiere = fs::read(chemin).unwrap();
    let (banc, id) = finie(programmes(), "sain.mp4");
    banc.remplacer(&entiere[..entiere.len() / 2], 2);
    assert_eq!(banc.mesuree().analyse, EtatAnalyse::Ratee);
    jamais_prete(&banc, &id);
    banc.remplacer(&entiere, 3);
    assert_eq!(banc.regardee(&id).restent, 0);
}

#[test]
fn change_pendant_la_mesure_l_ancienne_ne_sert_pas_a_la_nouvelle() {
    let dossier = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(dossier.path());
    fs::write(&bloque, "").unwrap();
    let (banc, id) = finie(programmes, "sain.mp4");
    banc.detail("lac");
    attendre("la mesure", || mesures(&banc).first().filter(|t| matches!(t.etat, EtatTravail::EnCours { .. })).map(drop));
    attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    banc.poser("clips/lac/lac.mp4", film("faible.mp4"), 5);
    fs::remove_file(&bloque).unwrap();
    assert!(matches!(banc.fin(&mesures(&banc)[0].id), EtatTravail::Echec { .. }));
    banc.au_calme();
    banc.vue_quand("lac", |v| v.fichier == EtatFichier::Present);
    let nouvelle = banc.regardee(&id);
    assert_eq!(restent(&nouvelle), [(Sujet::Volume, vec![Constat::Niveau { lufs: -21.8, voulu: -14.0, ecart: 1.0 }])]);
    // Remise telle qu'elle était, l'ancienne n'a pas de mesure à moitié faite.
    banc.remplacer(film("sain.mp4"), 1);
    jamais_prete(&banc, &id);
}

/// Un cache abîmé se refait ; il ne se croit pas.
#[test]
fn une_mesure_gardee_abimee_est_refaite() {
    let (mut banc, id) = finie(programmes(), "sain.mp4");
    assert_eq!(banc.regardee(&id).restent, 0);
    let gardee = || {
        let cache = walkdir::WalkDir::new(banc.chemin("ordi/cache")).into_iter().map(Result::unwrap);
        cache.map(|e| e.into_path()).find(|p| p.extension().is_some_and(|e| e == "analyse")).unwrap()
    };
    let chemin = gardee();
    let vraie = fs::read_to_string(&chemin).unwrap();
    let sans_duree = vraie.replacen("\"duree_s\":", "\"duree_s\":-", 1);
    for abimee in [vraie[..vraie.len() / 2].to_owned(), "{}".into(), "x".repeat(1 << 20), String::new(), sans_duree] {
        assert_ne!(abimee, vraie);
        fs::write(&chemin, &abimee).unwrap();
        banc.regie.fermer();
        banc.regie = ouvrir_avec(banc.dossier.path(), "ordi", programmes());
        banc.ok(json!({ "type": "demarrage" }));
        assert_eq!(banc.mesuree().restent, 0);
        assert_eq!(fs::read_to_string(&chemin).unwrap(), vraie);
    }
}

/// Une copie qui garde les dates, et par hasard la taille : la mesure de l'ancien fichier ne vaut pas pour le nouveau, même après un redémarrage.
#[test]
fn un_autre_fichier_de_meme_taille_et_de_meme_date_se_remesure() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    let (mut sain, mut faible) = (film("sain.mp4"), film("faible.mp4"));
    let taille = sain.len().max(faible.len()) + 16;
    for contenu in [&mut sain, &mut faible] {
        contenu.extend(((taille - contenu.len()) as u32).to_be_bytes());
        contenu.extend(b"free");
        contenu.resize(taille, 0);
    }
    banc.remplacer(&sain, 2);
    assert_eq!(banc.regardee(&id).restent, 0);
    banc.remplacer(&faible, 2);
    let controle = banc.mesuree();
    assert_eq!((controle.analyse, point(&controle, &Sujet::Volume).etat), (EtatAnalyse::Faite, EtatPoint::ARegler));
}
