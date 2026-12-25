//! Un envoi sur 127.0.0.1, et un téléphone qui écrit ses demandes octet par octet.
mod contenu;
mod duree;
mod refus;
mod servir;

use crate::serveur::{servir_avec, Delais, Envoi, DELAIS};
use crate::{adresse, Fichier, Legende};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};
use tempfile::TempDir;

const JETON: &str = "0123456789abcdef0123456789abcdef";

struct Essai {
    dossier: TempDir,
    hote: SocketAddr,
    ouvert: Arc<AtomicBool>,
    vues: Arc<AtomicUsize>,
    fil: Option<JoinHandle<io::Result<usize>>>,
}

#[derive(Debug, PartialEq)]
struct Recu {
    statut: u16,
    /// Sans la date, qui change d'une seconde à l'autre.
    entetes: Vec<String>,
    corps: Vec<u8>,
}

impl Recu {
    fn entete(&self, nom: &str) -> &str {
        self.entetes.iter().find_map(|e| e.strip_prefix(nom)?.strip_prefix(": ")).unwrap_or_default()
    }

    fn texte(&self) -> &str {
        std::str::from_utf8(&self.corps).unwrap()
    }
}

impl Essai {
    fn avec(fichiers: &[(&str, &[u8])]) -> Self {
        Self::ouvrir(DELAIS, fichiers, Vec::new())
    }

    fn ouvrir(delais: Delais, fichiers: &[(&str, &[u8])], legendes: Vec<Legende>) -> Self {
        let dossier = tempfile::tempdir().unwrap();
        let choisis = fichiers.iter().map(|(nom, contenu)| {
            let chemin = dossier.path().join(nom);
            std::fs::write(&chemin, contenu).unwrap();
            choisir(chemin)
        });
        let envoi = Envoi { jeton: JETON.into(), fichiers: choisis.collect(), legendes, ferme_le: "2026-12-25T17:42:00Z".into() };
        let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
        let hote = ecoute.local_addr().unwrap();
        assert_eq!(adresse(&ecoute, JETON).unwrap(), format!("http://{hote}/{JETON}/"));
        let (ouvert, vues) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicUsize::new(0)));
        let (continuer, compter) = (Arc::clone(&ouvert), Arc::clone(&vues));
        let fil = std::thread::spawn(move || servir_avec(delais, ecoute, envoi, || continuer.load(Ordering::Relaxed), move || {
            compter.fetch_add(1, Ordering::Relaxed);
        }));
        Self { dossier, hote, ouvert, vues, fil: Some(fil) }
    }

    fn chemin(&self, nom: &str) -> PathBuf {
        self.dossier.path().join(nom)
    }

    fn relier(&self) -> TcpStream {
        let flux = TcpStream::connect(self.hote).unwrap();
        flux.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        flux
    }

    fn brut(&self, demande: &str) -> Recu {
        let mut flux = self.relier();
        flux.write_all(demande.as_bytes()).unwrap();
        recevoir(flux)
    }

    /// `chemin` : après le jeton.
    fn demander(&self, methode: &str, chemin: &str, entetes: &str) -> Recu {
        self.brut(&format!("{methode} /{JETON}/{chemin} HTTP/1.1\r\nHost: {}\r\n{entetes}\r\n", self.hote))
    }

    fn prendre(&self, chemin: &str) -> Recu {
        self.demander("GET", chemin, "")
    }

    /// Le nombre de fichiers pris, et le temps que la fermeture a demandé.
    fn fermer(&mut self) -> (usize, Duration) {
        let debut = Instant::now();
        self.ouvert.store(false, Ordering::Relaxed);
        let pris = self.fil.take().unwrap().join().unwrap().unwrap();
        (pris, debut.elapsed())
    }
}

impl Drop for Essai {
    fn drop(&mut self) {
        self.ouvert.store(false, Ordering::Relaxed);
    }
}

fn choisir(chemin: PathBuf) -> Fichier {
    let infos = chemin.metadata().unwrap();
    Fichier { nom: chemin.file_name().unwrap().to_str().unwrap().into(), octets: infos.len(), modifie: infos.modified().unwrap_or(SystemTime::UNIX_EPOCH), chemin }
}

fn recevoir(mut flux: TcpStream) -> Recu {
    let mut tout = Vec::new();
    flux.read_to_end(&mut tout).unwrap();
    let fin = tout.windows(4).position(|m| m == b"\r\n\r\n").unwrap_or_else(|| unreachable!("réponse coupée : {} octets", tout.len()));
    let tete = String::from_utf8(tout[..fin].to_vec()).unwrap();
    let mut lignes = tete.split("\r\n").map(str::to_owned);
    let statut = lignes.next().unwrap().split(' ').nth(1).unwrap().parse().unwrap();
    Recu { statut, entetes: lignes.filter(|l| !l.starts_with("date:")).collect(), corps: tout[fin + 4..].to_vec() }
}
