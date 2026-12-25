//! Seul dans son processus : la mémoire des autres essais fausserait la mesure.
#![cfg(unix)]
use regie_telephone::{servir, Envoi, Fichier};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const OCTETS: u64 = 300_000_000;

#[test]
fn un_fichier_de_trois_cents_mega_octets_passe_sans_remplir_la_memoire() {
    // En kilo-octets.
    let memoire = || -> u64 {
        let sortie = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().unwrap();
        String::from_utf8(sortie.stdout).unwrap().trim().parse().unwrap()
    };
    let dossier = tempfile::tempdir().unwrap();
    let chemin = dossier.path().join("film.mp4");
    let creux = std::fs::File::create(&chemin).unwrap();
    creux.set_len(OCTETS).unwrap();
    let fichier = Fichier { chemin, nom: "film.mp4".into(), octets: OCTETS, modifie: creux.metadata().unwrap().modified().unwrap() };
    let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
    let hote = ecoute.local_addr().unwrap();
    let ouvert = Arc::new(AtomicBool::new(true));
    let continuer = Arc::clone(&ouvert);
    let envoi = Envoi { jeton: "jeton".into(), fichiers: vec![fichier], legendes: Vec::new(), ferme_le: String::new() };
    let fil = std::thread::spawn(move || servir(ecoute, envoi, || continuer.load(Ordering::Relaxed), || {}));
    let mut telephone = TcpStream::connect(hote).unwrap();
    write!(telephone, "GET /jeton/f/0 HTTP/1.1\r\nHost: {hote}\r\n\r\n").unwrap();
    let (mut morceau, mut recus) = (vec![0; 1 << 20], 0);
    let (depart, mut plus_haut) = (memoire(), 0);
    let mut prochaine = 0;
    loop {
        let lus = telephone.read(&mut morceau).unwrap();
        recus += lus as u64;
        if recus >= prochaine {
            plus_haut = plus_haut.max(memoire());
            prochaine += OCTETS / 20;
        }
        if lus == 0 {
            break;
        }
    }
    assert!(recus > OCTETS && recus < OCTETS + 2000, "{recus}");
    assert!(plus_haut < depart + 32 * 1024, "de {depart} à {plus_haut} Ko");
    ouvert.store(false, Ordering::Relaxed);
    assert_eq!(fil.join().unwrap().unwrap(), 1);
}
