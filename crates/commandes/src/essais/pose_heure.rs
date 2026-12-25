//! Une heure de son, pour les chiffres : `cargo test --release -p regie-commandes une_heure -- --ignored --nocapture`.
use super::studio::{partie, piste, Studio};
use regie_formats::Partie;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const MEMOIRE_MAX_KO: u64 = 100 * 1024;

fn lire(programme: &str, arguments: &[&str]) -> String {
    String::from_utf8_lossy(&Command::new(programme).args(arguments).output().unwrap().stdout).into_owned()
}

/// La mémoire de l'appli et celle de son plus gros programme, en Ko.
pub(super) fn memoire() -> (u64, u64) {
    let moi = std::process::id().to_string();
    let lignes = lire("/bin/ps", &["-axo", "pid=,ppid=,rss="]);
    let champs = lignes.lines().map(|l| l.split_whitespace().map(str::to_owned).collect::<Vec<_>>()).filter(|c| c.len() == 3);
    champs.fold((0, 0), |(ici, enfants), c| {
        let ko: u64 = c[2].parse().unwrap_or(0);
        (if c[0] == moi { ko } else { ici }, if c[1] == moi { enfants.max(ko) } else { enfants })
    })
}

/// Les octets des fichiers sans nom que l'appli tient ouverts dans son dossier d'essai.
fn provisoires(dossier: &str) -> u64 {
    let (mut taille, mut plus) = (0, 0);
    for ligne in lire("/usr/sbin/lsof", &["-p", &std::process::id().to_string(), "-F", "sn"]).lines() {
        match ligne.split_at(1) {
            ("s", octets) => taille = octets.parse().unwrap_or(0),
            ("n", nom) if nom.contains(dossier) => plus = plus.max(taille),
            _ => {}
        }
    }
    plus
}

#[test]
#[ignore = "deux minutes et quatre gigaoctets : lancé à part"]
fn une_heure_de_son_tient_dans_cent_megaoctets() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 3600.0, "anoisesrc=c=pink:r=48000:a=0.4:seed=1,tremolo=f=4:d=0.9");
    let (long, court) = (studio.morceau("long", "anoisesrc=c=pink:r=44100:d=3000:a=0.3:seed=2"), studio.morceau("court", "sine=f=330:r=48000:d=200"));
    let lente = Partie { vitesse: 0.85, ..partie(&long, 0.0) };
    let suite: Vec<Partie> = (0..15).map(|i| Partie { garder_hauteur: i % 2 == 0, vitesse: 1.1, ..partie(&court, f64::from(i) * 240.0) }).collect();
    let pistes = [piste(vec![lente]), piste(suite)];
    let (avant, _) = memoire();
    let (fini, dossier) = (AtomicBool::new(false), studio.banc.dossier.path().file_name().unwrap().to_str().unwrap().to_owned());
    let depart = Instant::now();
    let (pic, posee) = std::thread::scope(|fils| {
        let guet = fils.spawn(|| {
            let mut pic = (0, 0, 0);
            while !fini.load(Ordering::Relaxed) {
                let (ici, enfants) = memoire();
                pic = (pic.0.max(ici), pic.1.max(enfants), pic.2.max(provisoires(&dossier)));
                std::thread::sleep(Duration::from_millis(200));
            }
            pic
        });
        let posee = studio.poser(&video, &pistes).map(|(posee, _)| posee);
        fini.store(true, Ordering::Relaxed);
        (guet.join().unwrap(), posee.unwrap())
    });
    eprintln!("une heure : {:.0} s de travail ; appli {} Mo au plus ({} avant) ; FFmpeg {} Mo au plus ; provisoire {:.2} Go ; {:.2} LUFS", depart.elapsed().as_secs_f64(), pic.0 / 1024, avant / 1024, pic.1 / 1024, pic.2 as f64 / 1e9, posee.lufs);
    assert!(pic.0 < MEMOIRE_MAX_KO, "{} Ko", pic.0);
    assert!(pic.2 > 0 && pic.2 < 3600 * 48_000 * 8 + 1_000_000);
    assert_eq!(studio.restes(), Vec::<String>::new());
}
