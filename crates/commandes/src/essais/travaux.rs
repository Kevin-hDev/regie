//! Copies de lecture, arrêts et fermeture : rien ne tourne ni ne traîne après.
#[cfg(unix)]
use super::fabrique::attendre;
use super::plateau::*;
use super::*;
use regie_formats::{CodeErreur, EtatTravail, Evenement, GenreTravail};
#[cfg(unix)]
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
#[cfg(unix)]
use std::time::{Duration, Instant};

fn adresse(etat: EtatTravail) -> String {
    let EtatTravail::Fini { adresse: Some(adresse) } = etat else { unreachable!("{etat:?}") };
    adresse
}

pub(super) fn avec_un_film(programmes: Programmes) -> Banc {
    let banc = Banc::avec(programmes);
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.poser("clips/lac/script.txt", "Le lac", 1);
    // Une couverture : FFmpeg n'a pas d'affiche à tirer, seulement la copie.
    banc.poser("clips/lac/couverture.jpg", media("couverture.jpg"), 1);
    banc.ajouter("clips", "dossier");
    banc
}

/// Les fichiers du cache qui ne sont pas des affiches.
pub(super) fn copies(banc: &Banc) -> Vec<String> {
    let Ok(entrees) = fs::read_dir(banc.chemin("ordi/cache")) else { return Vec::new() };
    entrees.map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| !n.ends_with(".jpg")).collect()
}

#[test]
fn une_copie_de_lecture_se_fait_une_fois_et_sert_ensuite_de_suite() {
    let mut banc = avec_un_film(programmes());
    let recu = banc.ecouter();
    let (un, deux) = (banc.preparer("lac", "lac/film.mp4").unwrap(), banc.preparer("lac", "lac/film.mp4").unwrap());
    assert!(un.genre == GenreTravail::CopieDeLecture && un.video.is_some());
    let chemin = banc.regie.media(&adresse(banc.fin(&un.id))).unwrap();
    assert!(matches!(deux.etat, EtatTravail::Fini { .. }) || deux.id == un.id);
    assert_eq!(copies(&banc).len(), 1);
    assert_eq!(chemin.extension().unwrap(), "mp4");
    let parts: Vec<f64> = recu.try_iter().filter_map(|e| match e { Evenement::Travail { travail } if travail.id == un.id => Some(travail.etat), _ => None }).filter_map(|e| match e { EtatTravail::EnCours { part } => Some(part), _ => None }).collect();
    assert!(!parts.is_empty() && parts.windows(2).all(|p| p[0] <= p[1]) && parts.iter().all(|p| (0.0..=1.0).contains(p)), "{parts:?}");
    // Le début d'un MP4 prêt à lire : son sommaire est en tête.
    let octets = fs::read(&chemin).unwrap();
    let ou = |mot: &[u8]| octets.windows(4).position(|m| m == mot).unwrap();
    assert!(ou(b"moov") < ou(b"mdat"));
    // Après un redémarrage, même sans FFmpeg, elle est là tout de suite.
    banc.relancer();
    let prete = banc.preparer("lac", "lac/film.mp4").unwrap();
    assert_eq!(banc.regie.media(&adresse(prete.etat)).unwrap(), chemin);
    assert_eq!(banc.preparer("lac", "lac/script.txt").unwrap_err().code, CodeErreur::DemandeInvalide);
    assert_eq!(banc.preparer("lac", "../secret.mp4").unwrap_err().code, CodeErreur::HorsLimites);
}

#[test]
fn un_son_seul_se_prepare_aussi() {
    let banc = Banc::avec(programmes());
    banc.poser("clips/podcast/son.m4a", media("son.m4a"), 1);
    banc.ajouter("clips", "dossier");
    let copie = banc.preparer("podcast", "podcast/son.m4a").unwrap();
    assert!(banc.regie.media(&adresse(banc.fin(&copie.id))).is_ok());
}

#[test]
#[cfg(unix)]
fn arreter_tue_le_programme_l_attend_et_ne_laisse_rien() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, numero) = ffmpeg_sans_fin(outils.path());
    let banc = avec_un_film(programmes);
    let copie = banc.preparer("lac", "lac/film.mp4").unwrap();
    attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    assert!(vivant(&numero) && copies(&banc).len() == 1);
    // Redemandée pendant qu'elle tourne : c'est la même.
    assert_eq!(banc.preparer("lac", "lac/film.mp4").unwrap().id, copie.id);
    banc.ok(json!({ "type": "arreter_travail", "travail": copie.id }));
    assert_eq!(banc.fin(&copie.id), EtatTravail::Arrete);
    assert!(!vivant(&numero));
    assert_eq!(copies(&banc), Vec::<String>::new());
    let inconnu = json!({ "type": "arreter_travail", "travail": "inconnu" });
    assert_eq!(code(banc.agir(inconnu)), CodeErreur::Introuvable);
}

#[test]
#[cfg(unix)]
fn fermer_pendant_une_copie_prend_moins_de_cinq_secondes_et_ne_laisse_rien() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, numero) = ffmpeg_sans_fin(outils.path());
    let banc = avec_un_film(programmes);
    banc.preparer("lac", "lac/film.mp4").unwrap();
    attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    let debut = Instant::now();
    banc.regie.fermer();
    assert!(debut.elapsed() < Duration::from_secs(5), "{:?}", debut.elapsed());
    assert!(!vivant(&numero));
    assert_eq!(copies(&banc), Vec::<String>::new());
    assert_eq!(code(banc.agir(json!({ "type": "videos" }))), CodeErreur::Arrete);
    // Une seconde fermeture ne fait rien, et l'atelier est libre pour une autre fenêtre.
    banc.regie.fermer();
    assert!(ouvrir(banc.dossier.path(), "ordi").agir(action(json!({ "type": "videos" }))).is_ok());
}

#[test]
#[cfg(unix)]
fn fermer_attend_que_l_arret_soit_dit() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, numero) = ffmpeg_sans_fin(outils.path());
    let banc = avec_un_film(programmes);
    let dit = Arc::new(AtomicBool::new(false));
    let note = Arc::clone(&dit);
    banc.regie.ecouter(Box::new(move |evenement| {
        if matches!(evenement, Evenement::Travail { travail } if travail.etat == EtatTravail::Arrete) {
            std::thread::sleep(Duration::from_millis(300));
            note.store(true, Ordering::SeqCst);
        }
    }));
    banc.preparer("lac", "lac/film.mp4").unwrap();
    attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    banc.regie.fermer();
    assert!(dit.load(Ordering::SeqCst));
}

#[test]
#[cfg(unix)]
fn un_disque_plein_n_epuise_pas_l_ordinateur_a_refaire_la_meme_affiche() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, essais) = ffmpeg_sans_place(outils.path());
    let banc = Banc::avec(programmes);
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.ajouter("clips", "dossier");
    let recu = banc.ecouter();
    banc.videos();
    // Un écran ouvert : il redemande la liste à chaque annonce.
    let debut = Instant::now();
    while debut.elapsed() < Duration::from_secs(3) {
        if matches!(recu.recv_timeout(Duration::from_millis(100)), Ok(Evenement::Videos { .. })) {
            banc.videos();
        }
    }
    let faits = fs::read_to_string(&essais).unwrap().lines().count();
    assert!((1..=2).contains(&faits), "{faits} essais");
    // Rien n'est retenu contre la vidéo : ses mesures sont là, et l'affiche se retentera.
    assert!(banc.vue("lac").mesures.is_some());
    let erreur = banc.preparer("lac", "lac/film.mp4").unwrap();
    assert!(matches!(banc.fin(&erreur.id), EtatTravail::Echec { message } if message.contains("plein")));
}

#[test]
#[cfg(unix)]
fn les_mesures_arretees_ne_reprennent_qu_a_la_relecture_et_n_oublient_personne() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffprobe_blocable(outils.path(), 6);
    let banc = Banc::avec(programmes);
    for i in 0..6 {
        // Tout frais : lisibles au premier regard, il en faut un second. C'est lui qui se bloque, et quatre attendent leur tour.
        fs::create_dir_all(banc.chemin(&format!("clips/v{i}"))).unwrap();
        fs::write(banc.chemin(&format!("clips/v{i}/film.mp4")), media("film.mp4")).unwrap();
    }
    banc.ajouter("clips", "dossier");
    banc.videos();
    attendre("ffprobe", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    let mesurer = banc.travaux().into_iter().find(|t| matches!(t.etat, EtatTravail::EnCours { .. })).unwrap();
    banc.ok(json!({ "type": "arreter_travail", "travail": mesurer.id }));
    assert_eq!(banc.fin(&mesurer.id), EtatTravail::Arrete);
    assert!(!vivant(&numero));
    fs::remove_file(&bloque).unwrap();
    // Sur une machine chargée, un second regard a pu aboutir avant le blocage : seul compte que rien ne bouge plus.
    let etat = || (banc.videos().iter().filter(|v| v.mesures.is_some()).count(), banc.travaux().len());
    let arrete = etat();
    assert!(arrete.0 < 6);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(etat(), arrete);
    banc.relire();
    attendre("toutes les mesures", || banc.videos().iter().all(|v| v.mesures.is_some() && v.affiche.is_some()).then_some(()));
}

#[test]
fn ffmpeg_desinstalle_pendant_que_regie_tourne_se_dit_et_ne_juge_aucune_video() {
    let banc = Banc::avec(Programmes { ffmpeg: Some("/parti/ffmpeg".into()), ffprobe: Some("/parti/ffprobe".into()), ..Default::default() });
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.ajouter("clips", "dossier");
    let travail = banc.preparer("lac", "lac/film.mp4").unwrap();
    assert!(matches!(banc.fin(&travail.id), EtatTravail::Echec { message } if message.contains("FFmpeg")));
    banc.videos();
    banc.au_calme();
    let banc = Banc { regie: { banc.regie.fermer(); ouvrir_avec(banc.dossier.path(), "ordi", programmes()) }, dossier: banc.dossier };
    banc.vue_quand("lac", |v| v.mesures.is_some());
}
