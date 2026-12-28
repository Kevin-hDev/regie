//! L'onde d'un son : juste, lue une seule fois, arrêtable, et sans rien garder du son en mémoire.
#[cfg(unix)]
use super::fabrique::attendre;
use super::plateau::*;
use super::*;
use regie_formats::bornes::ONDE_BARRES;
use regie_formats::CodeErreur;
#[cfg(unix)]
use regie_formats::EtatTravail;
use std::process::Command;
#[cfg(unix)]
use std::time::{Duration, Instant};

impl Banc {
    fn onde(&self, chemin: &str) -> Result<Vec<u8>, Erreur> {
        match self.agir(json!({ "type": "onde", "video": self.vue("lac").id, "chemin": chemin }))? {
            Reponse::Onde(barres) => Ok(barres),
            autre => unreachable!("{autre:?}"),
        }
    }

    fn ondes_gardees(&self) -> Vec<PathBuf> {
        fs::read_dir(self.chemin("ordi/cache")).into_iter().flatten().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "onde")).collect()
    }
}

fn banc(programmes: Programmes) -> Banc {
    let banc = Banc::avec(programmes);
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.poser("clips/lac/couverture.jpg", media("couverture.jpg"), 1);
    banc.poser("clips/lac/script.txt", "Le lac", 1);
    banc
}

/// `lavfi` et ses réglages, posés dans le dossier de la vidéo.
fn son(banc: &Banc, nom: &str, lavfi: &str, reglages: &[&str]) {
    let fait = Command::new(programmes().ffmpeg.unwrap()).args(["-v", "error", "-nostdin", "-y", "-f", "lavfi", "-i", lavfi]).args(reglages).arg(banc.chemin("clips/lac").join(nom)).status().unwrap();
    assert!(fait.success(), "{nom}");
}

#[test]
fn elle_suit_le_son() {
    let banc = banc(programmes());
    son(&banc, "monte.wav", "aevalsrc=exprs='t/4*sin(2*PI*440*t)':s=44100:d=4", &[]);
    // Rien que dans les aigus, et à gauche seulement : une lecture en basse qualité, ou qui mélange les côtés, ne verrait rien.
    son(&banc, "aigu.wav", "aevalsrc=exprs='0.2*sin(2*PI*15000*t)*gte(t,1)|0':s=48000:d=2", &[]);
    son(&banc, "oppose.wav", "aevalsrc=exprs='0.2*sin(2*PI*440*t)|-0.2*sin(2*PI*440*t)':s=48000:d=1", &[]);
    son(&banc, "muet.m4a", "anullsrc=d=1", &[]);
    son(&banc, "sans-son.mp4", "color=s=64x64:d=1", &["-pix_fmt", "yuv420p"]);
    // L'image dure deux fois plus que le son : l'onde suit la vidéo, avec du silence à la fin.
    son(&banc, "court.mkv", "color=s=64x64:d=2", &["-f", "lavfi", "-i", "sine=d=1", "-pix_fmt", "yuv420p"]);
    banc.ajouter("clips", "dossier");
    let onde = |nom: &str| banc.onde(&format!("lac/{nom}")).unwrap();

    let monte = onde("monte.wav");
    assert_eq!((monte.len(), monte.iter().max()), (ONDE_BARRES, Some(&255)));
    assert!(monte.iter().enumerate().all(|(i, h)| (f64::from(*h) - i as f64 * 0.255).abs() < 6.0), "{monte:?}");
    let aigu = onde("aigu.wav");
    assert!(aigu[..495].iter().all(|h| *h == 0) && aigu[505..].iter().all(|h| *h > 200), "{aigu:?}");
    assert!(onde("oppose.wav").iter().all(|h| *h > 200));
    assert_eq!(onde("muet.m4a"), [0; ONDE_BARRES]);
    assert_eq!(onde("sans-son.mp4"), Vec::<u8>::new());
    let court = onde("court.mkv");
    assert!(court[20..480].iter().all(|h| *h > 200) && court[520..].iter().all(|h| *h == 0), "{court:?}");
    assert_eq!(onde("film.mp4").len(), ONDE_BARRES);
}

#[test]
fn gardee_elle_revient_sans_programme_et_le_cache_vide_ou_abime_se_refait() {
    let mut banc = banc(programmes());
    banc.ajouter("clips", "dossier");
    let faite = banc.onde("lac/film.mp4").unwrap();
    let [gardee] = banc.ondes_gardees().try_into().unwrap();
    for abimee in [None, Some(vec![7; 12]), Some(vec![7; 100_000])] {
        match abimee {
            None => fs::remove_dir_all(banc.chemin("ordi/cache")).unwrap(),
            Some(octets) => fs::write(&gardee, octets).unwrap(),
        }
        assert_eq!(banc.onde("lac/film.mp4").unwrap(), faite);
        assert_eq!(banc.ondes_gardees(), std::slice::from_ref(&gardee));
    }
    banc.relancer();
    assert_eq!(banc.onde("lac/film.mp4").unwrap(), faite);
    // Le fichier change : son onde aussi, et là il faut FFmpeg.
    banc.poser("clips/lac/film.mp4", media("debout.mp4"), 5);
    assert_eq!(banc.onde("lac/film.mp4").unwrap_err().code, CodeErreur::ProgrammeAbsent);
}

#[test]
fn ce_qui_n_a_pas_d_onde_est_refuse() {
    let banc = banc(programmes());
    banc.poser("clips/lac/abime.mp4", "pas une vidéo", 1);
    banc.poser("clips/lac/coupe.mp4", &media("film.mp4")[..3000], 1);
    banc.poser("secret.mp4", media("film.mp4"), 1);
    banc.ajouter("clips", "dossier");
    let refus = [
        ("lac/script.txt", CodeErreur::DemandeInvalide),
        ("lac/couverture.jpg", CodeErreur::DemandeInvalide),
        ("lac/abime.mp4", CodeErreur::FichierIllisible),
        ("lac/coupe.mp4", CodeErreur::FichierIllisible),
        ("lac/parti.mp4", CodeErreur::Introuvable),
        ("../secret.mp4", CodeErreur::HorsLimites),
    ];
    for (chemin, code) in refus {
        assert_eq!(banc.onde(chemin).unwrap_err().code, code, "{chemin}");
    }
    assert_eq!(banc.ondes_gardees(), Vec::<PathBuf>::new());
}

/// FFmpeg retenu, l'atelier répond encore ; relâché, il n'a servi qu'une fois pour deux demandes.
#[test]
#[cfg(unix)]
fn demandee_deux_fois_en_meme_temps_le_fichier_ne_se_lit_qu_une_fois() {
    let outils = tempfile::tempdir().unwrap();
    let (vrais, bloque, numero) = ffmpeg_retenu(outils.path());
    fs::write(&bloque, "").unwrap();
    let appels = outils.path().join("appels");
    let compte = script(&outils.path().join("compte"), &format!("echo un >> '{}'\nexec '{}' \"$@\"", appels.display(), vrais.ffmpeg.unwrap().display()));
    let banc = banc(Programmes { ffmpeg: Some(compte), ffprobe: vrais.ffprobe, ..Default::default() });
    banc.ajouter("clips", "dossier");
    banc.au_calme();
    std::thread::scope(|fils| {
        let deux = [(); 2].map(|()| fils.spawn(|| banc.onde("lac/film.mp4").unwrap()));
        attendre("le programme", || numero.exists().then_some(()));
        attendre("la seconde demande", || (banc.travaux().iter().filter(|t| matches!(t.etat, EtatTravail::EnCours { .. })).count() == 2).then_some(()));
        // Les mesures n'attendent pas derrière elle non plus.
        banc.poser("clips/mer/film.mp4", media("film.mp4"), 2);
        banc.poser("clips/mer/couverture.jpg", media("couverture.jpg"), 2);
        banc.relire();
        banc.vue_quand("mer", |v| v.mesures.is_some());
        fs::remove_file(&bloque).unwrap();
        let [un, deux] = deux.map(|d| d.join().unwrap());
        assert!(un == deux && un.len() == ONDE_BARRES);
    });
    assert_eq!(fs::read_to_string(appels).unwrap().lines().count(), 1);
}

#[test]
#[cfg(unix)]
fn fermer_l_arrete_et_ce_qui_change_pendant_ne_se_garde_pas() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(outils.path());
    fs::write(&bloque, "").unwrap();
    let banc = banc(programmes);
    banc.ajouter("clips", "dossier");
    std::thread::scope(|fils| {
        let changee = fils.spawn(|| banc.onde("lac/film.mp4").unwrap_err().code);
        attendre("le programme", || numero.exists().then_some(()));
        banc.poser("clips/lac/film.mp4", media("debout.mp4"), 5);
        fs::remove_file(&bloque).unwrap();
        assert_eq!(changee.join().unwrap(), CodeErreur::ChangeAilleurs);
        assert_eq!(banc.ondes_gardees(), Vec::<PathBuf>::new());

        fs::write(&bloque, "").unwrap();
        fs::remove_file(&numero).unwrap();
        let arretees = [(); 2].map(|()| fils.spawn(|| banc.onde("lac/film.mp4").unwrap_err().code));
        attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
        let debut = Instant::now();
        banc.regie.fermer();
        assert!(debut.elapsed() < Duration::from_secs(2) && !vivant(&numero));
        assert_eq!(arretees.map(|a| a.join().unwrap()), [CodeErreur::Arrete; 2]);
        assert_eq!(banc.ondes_gardees(), Vec::<PathBuf>::new());
    });
}

/// `cargo test --release -p regie-commandes onde_d_une_heure -- --ignored --nocapture`.
#[test]
#[cfg(unix)]
#[ignore = "une heure de son à fabriquer : lancé à part"]
fn l_onde_d_une_heure_ne_garde_rien_en_memoire() {
    use super::pose_heure::memoire;
    use std::sync::atomic::{AtomicBool, Ordering};
    let banc = banc(programmes());
    for (nom, duree) in [("minute.m4a", "60"), ("heure.m4a", "3600")] {
        son(&banc, nom, &format!("anoisesrc=c=pink:r=48000:a=0.4:d={duree}"), &["-ac", "2"]);
    }
    banc.ajouter("clips", "dossier");
    banc.videos();
    banc.au_calme();
    for nom in ["minute.m4a", "heure.m4a"] {
        let (avant, fini, debut) = (memoire().0, AtomicBool::new(false), Instant::now());
        let (pic, barres) = std::thread::scope(|fils| {
            let guet = fils.spawn(|| {
                let mut pic = (0, 0);
                while !fini.load(Ordering::Relaxed) {
                    let (ici, enfants) = memoire();
                    pic = (pic.0.max(ici), pic.1.max(enfants));
                    std::thread::sleep(Duration::from_millis(20));
                }
                pic
            });
            let barres = banc.onde(&format!("lac/{nom}"));
            fini.store(true, Ordering::Relaxed);
            (guet.join().unwrap(), barres.unwrap())
        });
        eprintln!("{nom} : {:.2} s ; appli {} Ko au plus ({avant} avant) ; FFmpeg {} Ko au plus", debut.elapsed().as_secs_f64(), pic.0, pic.1);
        assert!(barres.len() == ONDE_BARRES && barres.iter().all(|h| *h > 50));
        assert!(pic.0 < avant + 10 * 1024, "l'appli a gardé du son : {} Ko", pic.0);
    }
}

/// Un gros lot de mesures, ou une copie de lecture, ne la fait pas attendre.
#[test]
#[cfg(unix)]
fn elle_n_attend_pas_derriere_les_mesures() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffprobe_blocable(outils.path(), 0);
    let banc = banc(programmes);
    banc.ajouter("clips", "dossier");
    banc.videos();
    attendre("les mesures bloquées", || numero.exists().then_some(()));
    fs::remove_file(&bloque).unwrap();
    assert_eq!(banc.onde("lac/film.mp4").unwrap().len(), ONDE_BARRES);
    assert!(vivant(&numero), "les mesures devaient encore tourner");
}
