//! « Ajouter » quand ça tourne mal : disque plein, arrêt, copie ratée, montage ou vidéo changés pendant ce temps.
use super::preparer::Atelier;
use super::*;
use crate::essais::fabrique::attendre;
use crate::essais::plateau::{media, programmes};
#[cfg(unix)]
use crate::{essais::plateau::{ffmpeg_retenu, script, FFPROBE}, Programmes};
use regie_formats::{EtatTravail, GenreTravail};
#[cfg(unix)]
use regie_formats::Travail;
use std::fs;
#[cfg(unix)]
use std::path::Path;

/// Un montage, trois fichiers d'ailleurs, et FFprobe qui attend au troisième tant que `bloque` existe : le moment d'intervenir.
#[cfg(unix)]
fn retenu() -> (Atelier, Travail, tempfile::TempDir) {
    let dossier = tempfile::tempdir().unwrap();
    let ici = |nom: &str| dossier.path().join(nom).display().to_string();
    fs::write(ici("bloque"), "").unwrap();
    // Le film à « Monter », puis les deux premiers fichiers, passent.
    let lignes = format!("echo un >> '{0}'\nif [ $(wc -l < '{0}') -gt 3 ]; then : > '{1}'; while [ -e '{2}' ]; do sleep 0.02; done; fi\nexec {FFPROBE} \"$@\"", ici("appels"), ici("attend"), ici("bloque"));
    let ffprobe = script(&dossier.path().join("ffprobe"), &lignes);
    let atelier = Atelier::neuf(Programmes { ffprobe: Some(ffprobe), ..programmes() });
    let ajouts = ["a.mp4", "b.mp4", "c.mp4"].map(|nom| atelier.dehors(nom, media("film.mp4")));
    let travail = atelier.demander(json!(ajouts), true, Some(0.0), None).unwrap();
    attendre("FFprobe retenu", || dossier.path().join("attend").exists().then_some(()));
    (atelier, travail, dossier)
}

#[cfg(unix)]
fn lacher(dossier: &Path) {
    fs::remove_file(dossier.join("bloque")).unwrap();
}

fn medias(atelier: &Atelier) -> std::path::PathBuf {
    atelier.scene.banc.chemin("videos/film/médias")
}

#[cfg(unix)]
#[test]
fn un_disque_plein_se_dit_avant_de_rien_creer() {
    let atelier = Atelier::neuf(programmes());
    let dehors = atelier.dehors("a.mp4", media("film.mp4"));
    let avant = atelier.scene.banc.photo("videos");
    crate::pose::place::essai::place_libre(Some(0));
    let refus = atelier.demander(json!([dehors]), true, None, None).unwrap_err();
    crate::pose::place::essai::place_libre(None);
    assert!(refus.message.contains("place"), "{refus:?}");
    assert_eq!((atelier.scene.banc.photo("videos"), medias(&atelier).exists()), (avant, false));
}

#[cfg(unix)]
#[test]
fn une_copie_qui_rate_ne_laisse_rien_et_un_arret_non_plus() {
    let (atelier, travail, dossier) = retenu();
    let avant = atelier.scene.montage();
    // Le deuxième disparaît après sa mesure : le premier est déjà copié quand la copie rate.
    fs::remove_file(atelier.scene.banc.chemin("perso/b.mp4")).unwrap();
    lacher(dossier.path());
    let fin = atelier.scene.banc.fin(&travail.id);
    assert_eq!(fin, EtatTravail::Echec { message: "Le disque n'a pas répondu comme prévu. Vérifie qu'il est branché, puis recommence.".into() });
    assert_eq!((atelier.scene.montage(), medias(&atelier).exists()), (avant, false));

    let (atelier, travail, _dossier) = retenu();
    let avant = atelier.scene.montage();
    atelier.scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
    assert_eq!(atelier.scene.banc.fin(&travail.id), EtatTravail::Arrete);
    assert_eq!((atelier.scene.montage(), medias(&atelier).exists()), (avant, false));
}

/// Les copies faites, l'arrêt tombe avant l'inscription : un ajout devant le nôtre le fait attendre, le temps de prendre le verrou avant lui.
#[test]
fn un_arret_apres_la_copie_ne_laisse_rien() {
    let atelier = Atelier::neuf(programmes());
    let ajouts = ["a.mp4", "b.mp4"].map(|nom| atelier.dehors(nom, media("film.mp4")));
    let (partir, attendre_le_depart) = std::sync::mpsc::channel::<()>();
    let travaux = &atelier.scene.banc.regie.travaux;
    travaux.lancer(GenreTravail::AjouterAuMontage, None, None, move |_| { let _ = attendre_le_depart.recv(); Ok(None) }).unwrap();
    let travail = atelier.demander(json!(ajouts), true, Some(0.0), None).unwrap();
    let tenu = atelier.scene.banc.regie.etat.lock().unwrap();
    partir.send(()).unwrap();
    attendre("les deux copies", || fs::read_dir(medias(&atelier)).ok().map(Iterator::count).filter(|n| *n == 3));
    travaux.arreter(&travail.id).unwrap();
    drop(tenu);
    assert_eq!(atelier.scene.banc.fin(&travail.id), EtatTravail::Arrete);
    assert_eq!((atelier.scene.montage().medias.len(), medias(&atelier).exists()), (1, false));
}

#[cfg(unix)]
#[test]
fn deux_ajouts_pendant_qu_on_change_le_montage_tout_reste() {
    let (atelier, premier, dossier) = retenu();
    let second = atelier.demander(json!([atelier.dehors("d.mp4", media("film.mp4"))]), true, None, None).unwrap();
    atelier.scene.changer("silence", json!([{ "quoi": "plans_muets", "muets": true }])).unwrap();
    lacher(dossier.path());
    for travail in [premier, second] {
        let fin = atelier.scene.banc.fin(&travail.id);
        assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");
    }
    let montage = atelier.scene.montage();
    assert_eq!((montage.plans_muets, montage.medias.len(), montage.plans.len()), (true, 5, 4));
}

#[cfg(unix)]
#[test]
fn la_video_retiree_pendant_l_ajout_ne_recoit_rien() {
    let (atelier, travail, dossier) = retenu();
    atelier.scene.banc.ok(json!({ "type": "retirer_videos", "videos": [atelier.scene.id] }));
    lacher(dossier.path());
    let fin = atelier.scene.banc.fin(&travail.id);
    assert!(matches!(fin, EtatTravail::Echec { .. }), "{fin:?}");
    assert!(!medias(&atelier).exists());
}

/// La préparation en route a lu le montage avant l'ajout : une autre la suit.
#[cfg(unix)]
#[test]
fn ajoute_pendant_une_preparation_le_fichier_est_prepare_aussi() {
    let dossier = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(dossier.path());
    let atelier = Atelier::neuf(programmes);
    let plan = atelier.poser_dedans("plan.mp4", super::ajouter::TOURNEE);
    fs::write(&bloque, "").unwrap();
    atelier.lancer();
    attendre("FFmpeg retenu", || numero.exists().then_some(()));
    let travail = atelier.demander(json!([plan]), false, Some(0.0), None).unwrap();
    assert!(matches!(atelier.scene.banc.fin(&travail.id), EtatTravail::Fini { .. }));
    fs::remove_file(&bloque).unwrap();
    atelier.attendre_les_copies();
    assert_eq!(atelier.scene.vu().a_preparer, 0);
}
