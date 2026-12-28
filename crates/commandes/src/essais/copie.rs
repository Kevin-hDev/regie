//! Copier dans l'atelier ce qu'on dépose : rien d'écrasé, rien d'incomplet, les originaux intacts.
use super::fabrique::vieillir;
use super::*;
use crate::ecriture::coupure;
use regie_formats::{Bilan, CodeErreur, Decoupe, EtatTravail, GenreTravail};

fn copier(banc: &Banc, fichiers: &[&str]) -> Result<Bilan, Erreur> {
    let lieux = banc.regie.autoriser(&fichiers.iter().map(|f| banc.chemin(f)).collect::<Vec<_>>())?;
    match banc.agir(json!({ "type": "copier_dans_atelier", "lieux": lieux }))? {
        Reponse::CopierDansAtelier(b) => Ok(b),
        autre => unreachable!("{autre:?}"),
    }
}

fn noms(banc: &Banc) -> Vec<String> {
    let racine = banc.chemin("Regie/Mes vidéos");
    banc.photo("Regie/Mes vidéos").into_keys().map(|c| c.strip_prefix(&racine).unwrap().to_str().unwrap().replace('\\', "/")).collect()
}

#[test]
fn ce_qu_on_depose_devient_des_videos_sans_rien_ecraser() {
    let banc = Banc::sans_source();
    banc.poser("bureau/film.mp4", "un", 5);
    banc.poser("autre/film.mp4", "deux", 1);
    banc.poser("bureau/photo.jpg", "image", 1);
    let avant = (banc.photo("bureau"), banc.photo("autre"));
    assert_eq!(copier(&banc, &["bureau/film.mp4", "bureau/photo.jpg"]).unwrap().ajoutees, 1);
    assert_eq!(copier(&banc, &["autre/film.mp4"]).unwrap().ajoutees, 1);
    assert_eq!(noms(&banc), ["film/5 Montage/film.mp4", "film 2/5 Montage/film.mp4"]);
    assert_eq!(fs::read(banc.chemin("Regie/Mes vidéos/film/5 Montage/film.mp4")).unwrap(), b"un");
    assert_eq!((banc.photo("bureau"), banc.photo("autre")), avant);
    let date = |f: &str| banc.chemin(f).metadata().unwrap().modified().unwrap();
    assert_eq!(date("Regie/Mes vidéos/film/5 Montage/film.mp4"), date("bureau/film.mp4"));
    // Une seule source, et la relecture ne trouve rien de neuf.
    let sources = banc.sources();
    assert_eq!((sources.len(), sources[0].nom.as_str(), sources[0].decoupe), (1, "Mes vidéos", Decoupe::Dossier));
    assert_eq!((banc.relire().ajoutees, banc.videos().len()), (0, 2));
    assert_eq!(banc.historique(), ["Vidéo copiée", "Vidéo copiée", "Dossier « Mes vidéos » ajouté"]);
    let travaux = banc.travaux();
    assert!(travaux.len() == 2 && travaux.iter().all(|t| t.genre == GenreTravail::Copie && t.etat == EtatTravail::Fini { adresse: None }));
}

#[test]
fn seuls_des_fichiers_video_ou_son_choisis_se_copient() {
    let banc = Banc::sans_source();
    banc.poser("bureau/note.txt", "texte", 1);
    fs::create_dir(banc.chemin("bureau/dossier.mp4")).unwrap();
    assert_eq!(copier(&banc, &["bureau/note.txt", "bureau/dossier.mp4"]).unwrap_err().code, CodeErreur::DemandeInvalide);
    let jamais_choisi = banc.chemin("bureau/note.txt");
    assert_eq!(code(banc.agir(json!({ "type": "copier_dans_atelier", "lieux": [banc.chemin("perso").join("x.mp4")] }))), CodeErreur::HorsLimites);
    assert!(jamais_choisi.is_file() && noms(&banc).is_empty() && banc.sources().is_empty());
}

#[test]
fn coupee_n_importe_ou_la_copie_ne_laisse_jamais_un_fichier_incomplet() {
    let gros = vec![7; 2 * 1024 * 1024 + 5];
    let mut messages = Vec::new();
    for pas in 0..100 {
        let mut banc = Banc::sans_source();
        banc.poser("bureau/a.mp4", &gros, 1);
        banc.poser("bureau/b.mp4", "petit", 1);
        coupure::apres(Some(pas));
        let resultat = copier(&banc, &["bureau/a.mp4", "bureau/b.mp4"]);
        coupure::apres(None);
        let reussie = resultat.is_ok();
        messages.extend(resultat.err().map(|e| e.message));
        for nom in noms(&banc) {
            let attendu: &[u8] = if nom.ends_with("a.mp4") { &gros } else { b"petit" };
            assert!(["a/5 Montage/a.mp4", "b/5 Montage/b.mp4"].contains(&nom.as_str()), "reste au pas {pas} : {nom}");
            assert_eq!(fs::read(banc.chemin("Regie/Mes vidéos").join(&nom)).unwrap(), attendu, "incomplet au pas {pas}");
        }
        let dossiers = fs::read_dir(banc.chemin("Regie/Mes vidéos")).unwrap().count();
        assert_eq!(dossiers, noms(&banc).len(), "dossier vide au pas {pas}");
        // Après redémarrage : les deux vidéos ou aucune, jamais une fiche sans fichier.
        banc.relancer();
        banc.relire();
        let vues = banc.videos();
        assert_eq!(vues.len(), noms(&banc).len(), "au pas {pas}");
        assert!(vues.iter().all(|v| v.fichier == regie_formats::EtatFichier::Present));
        if reussie {
            assert!(pas > 8 && vues.len() == 2);
            assert!(messages.iter().all(|m| m.contains("disque est plein")), "{messages:?}");
            return;
        }
    }
    unreachable!("la copie ne passe jamais")
}

#[test]
fn les_restes_d_un_arret_brutal_ne_sont_pas_des_videos_et_finissent_par_partir() {
    let banc = Banc::sans_source();
    banc.poser("bureau/a.mp4", "a", 1);
    copier(&banc, &["bureau/a.mp4"]).unwrap();
    // L'ordinateur s'est éteint pendant une copie : un temporaire à moitié écrit.
    banc.poser("Regie/Mes vidéos/.1234.regie-tmp", "moitié", 1);
    assert_eq!((banc.relire().ajoutees, banc.videos().len()), (0, 1));
    copier(&banc, &["bureau/a.mp4"]).unwrap();
    assert_eq!(noms(&banc), ["a/5 Montage/a.mp4", "a 2/5 Montage/a.mp4"]);
}

#[test]
fn fermer_pendant_une_copie_vers_l_atelier_l_arrete_et_ne_laisse_rien() {
    let banc = Banc::sans_source();
    banc.poser("bureau/long.mp4", "", 1);
    // Assez long pour que la copie dure encore. Pas plus : sous Windows, un fichier vide prend toute sa place sur le disque.
    fs::File::options().write(true).open(banc.chemin("bureau/long.mp4")).unwrap().set_len(std::env::var("GO_ESSAI").unwrap().parse::<u64>().unwrap() << 30).unwrap();
    let depart = std::time::Instant::now();
    eprintln!("fichier pose");
    let recu = banc.ecouter();
    std::thread::scope(|fils| {
        let copie = fils.spawn(|| copier(&banc, &["bureau/long.mp4"]));
        while !matches!(recu.recv().unwrap(), regie_formats::Evenement::Travail { travail } if matches!(travail.etat, EtatTravail::EnCours { part } if part > 0.0)) {}
        eprintln!("premiere avancee : {:?}", depart.elapsed());
        assert_eq!(noms(&banc).len(), 1);
        let debut = std::time::Instant::now();
        banc.regie.fermer();
        assert!(debut.elapsed().as_secs() < 5);
        eprintln!("ferme : {:?}", depart.elapsed());
        let erreur = copie.join().unwrap().unwrap_err();
        assert_eq!(erreur.code, CodeErreur::Arrete, "{erreur:?}");
        eprintln!("rendu : {erreur:?}");
    });
    assert!(noms(&banc).is_empty());
}

#[test]
fn un_second_ordinateur_reprend_la_meme_source() {
    let banc = Banc::sans_source();
    banc.poser("bureau/a.mp4", "a", 1);
    copier(&banc, &["bureau/a.mp4"]).unwrap();
    banc.regie.fermer();
    let banc = Banc { regie: ouvrir(banc.dossier.path(), "portable"), dossier: banc.dossier };
    let lieu = banc.autoriser("Regie");
    banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" }));
    banc.poser("bureau/b.mp4", "b", 1);
    copier(&banc, &["bureau/b.mp4"]).unwrap();
    assert_eq!((banc.sources().len(), banc.relire().ajoutees, banc.videos().len()), (1, 0, 2));
    assert!(banc.videos().iter().all(|v| v.fichier == regie_formats::EtatFichier::Present));
}

#[test]
fn un_fichier_qui_change_pendant_la_copie_n_est_pas_garde() {
    let banc = Banc::sans_source();
    banc.poser("bureau/a.mp4", vec![1; 3 * 1024 * 1024], 1);
    let chemin = banc.chemin("bureau/a.mp4");
    let (envoi, recu) = std::sync::mpsc::channel();
    // La première annonce de la copie : l'export écrit encore.
    banc.regie.ecouter(Box::new(move |e| {
        if matches!(&e, regie_formats::Evenement::Travail { travail } if matches!(travail.etat, EtatTravail::EnCours { .. })) && envoi.send(()).is_ok() {
            vieillir(&chemin, 9);
        }
    }));
    let resultat = copier(&banc, &["bureau/a.mp4"]);
    assert!(recu.try_recv().is_ok());
    assert_eq!(resultat.unwrap_err().code, CodeErreur::ChangeAilleurs);
    assert!(noms(&banc).is_empty() && banc.videos().is_empty());
}
