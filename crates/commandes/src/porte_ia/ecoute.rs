//! L'écoute de la porte : sur cet ordinateur seulement, une connexion à la fois, un salut et sa preuve, puis une ligne reçue, une ligne rendue. Ne connaît pas Régie.
use regie_formats::bornes::{IA_LECTURE_S, IA_LIGNE_OCTETS, IA_SALUT_OCTETS};
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// Une demande déjà comprise se finit ; au-delà, la fermeture n'attend plus.
const ARRET_MAX: Duration = Duration::from_secs(2);
const PAUSE: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Arret {
    demande: AtomicBool,
    /// La connexion dont la ligne est attendue, pour la couper. Vide pendant la réponse : ce qui vient d'être écrit doit pouvoir se dire.
    attendue: Mutex<Option<TcpStream>>,
}

impl Arret {
    fn attendue(&self) -> MutexGuard<'_, Option<TcpStream>> {
        self.attendue.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub(crate) struct Ecoute {
    port: u16,
    arret: Arc<Arret>,
    /// Coupé quand le fil est fini, même par une panique.
    fini: Receiver<()>,
}

impl Ecoute {
    /// `prouver` reçoit le salut, `repondre` la demande ; chacun rend la ligne à envoyer. `None` : la connexion se ferme sans un mot.
    pub(crate) fn ouvrir(prouver: impl Fn(&[u8]) -> Option<Vec<u8>> + Send + 'static, repondre: impl Fn(&[u8]) -> Option<Vec<u8>> + Send + 'static) -> io::Result<Self> {
        let porte = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = porte.local_addr()?.port();
        let arret = Arc::<Arret>::default();
        let (fil, fini) = channel();
        let vu = Arc::clone(&arret);
        thread::Builder::new().name("porte-ia".into()).spawn(move || {
            let _fil = fil;
            // Reprise après `_fil`, donc lâchée avant : qui apprend la fin du fil trouve le port déjà rendu.
            let porte = porte;
            servir(&porte, &vu, prouver, repondre);
        })?;
        Ok(Self { port, arret, fini })
    }

    pub(crate) fn port(&self) -> u16 {
        self.port
    }

    /// Rend la main une fois le fil fini, ou à l'échéance.
    pub(crate) fn fermer(self, echeance: Instant) {
        self.arret.demande.store(true, SeqCst);
        if let Some(flux) = self.arret.attendue().as_ref() {
            // Déjà coupée par l'autre bout : il n'y a plus rien à couper.
            let _coupee = flux.shutdown(Shutdown::Both);
        }
        let attente = echeance.saturating_duration_since(Instant::now()).min(ARRET_MAX);
        // Le fil dort jusqu'à la prochaine connexion : en voici une. Refusée, il est déjà parti.
        let _reveil = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, self.port).into(), attente.max(Duration::from_millis(1)));
        let _fini = self.fini.recv_timeout(attente);
    }
}

fn servir(porte: &TcpListener, arret: &Arret, prouver: impl Fn(&[u8]) -> Option<Vec<u8>>, repondre: impl Fn(&[u8]) -> Option<Vec<u8>>) {
    loop {
        let flux = porte.accept();
        if arret.demande.load(SeqCst) {
            return;
        }
        match flux {
            // Une demande qui fait paniquer ne ferme pas la porte aux suivantes. Une connexion ratée ne regarde qu'elle.
            Ok((flux, _)) => match catch_unwind(AssertUnwindSafe(|| traiter(&flux, arret, &prouver, &repondre))) {
                Ok(Ok(())) => {}
                Ok(Err(panne)) => eprintln!("porte des IA, connexion perdue : {:?}", panne.kind()),
                Err(_) => eprintln!("porte des IA, demande abandonnée"),
            },
            Err(panne) => {
                eprintln!("porte des IA, connexion refusée : {:?}", panne.kind());
                // Trop de fichiers ouverts, par exemple : la panne revient aussitôt, et la boucle prendrait un cœur entier.
                thread::sleep(PAUSE);
            }
        }
    }
}

fn traiter(flux: &TcpStream, arret: &Arret, prouver: impl Fn(&[u8]) -> Option<Vec<u8>>, repondre: impl Fn(&[u8]) -> Option<Vec<u8>>) -> io::Result<()> {
    *arret.attendue() = Some(flux.try_clone()?);
    // Relu une fois la connexion rangée : un arrêt venu juste avant ne l'a pas vue.
    // Se taire ou raccrocher avant d'avoir montré un jeton n'est pas une panne : un inconnu en remplirait les traces.
    let ligne = if arret.demande.load(SeqCst) { None } else { recevoir(flux, prouver).unwrap_or(None) };
    *arret.attendue() = None;
    match ligne {
        Some(ligne) if !arret.demande.load(SeqCst) => match repondre(&ligne) {
            Some(reponse) => AvantEcheance::dans(flux).write_all(&reponse),
            None => Ok(()),
        },
        _ => Ok(()),
    }
}

/// La demande, qui ne vient qu'une fois la preuve rendue.
fn recevoir(flux: &TcpStream, prouver: impl Fn(&[u8]) -> Option<Vec<u8>>) -> io::Result<Option<Vec<u8>>> {
    let mut lecteur = BufReader::new(AvantEcheance::dans(flux));
    let Some(preuve) = lire(&mut lecteur, IA_SALUT_OCTETS)?.and_then(|salut| prouver(&salut)) else { return Ok(None) };
    AvantEcheance::dans(flux).write_all(&preuve)?;
    lire(&mut lecteur, IA_LIGNE_OCTETS)
}

/// `None` : l'autre bout s'est tu avant la fin de la ligne, ou elle dépasse la limite.
fn lire(lecteur: &mut impl BufRead, octets: usize) -> io::Result<Option<Vec<u8>>> {
    let mut ligne = Vec::new();
    lecteur.take(octets as u64 + 1).read_until(b'\n', &mut ligne)?;
    Ok((ligne.pop() == Some(b'\n')).then_some(ligne))
}

/// Le délai vaut pour tout ce qui se lit : octet par octet, une connexion garderait sinon la seule place.
struct AvantEcheance<'a> {
    flux: &'a TcpStream,
    fin: Instant,
}

impl<'a> AvantEcheance<'a> {
    fn dans(flux: &'a TcpStream) -> Self {
        Self { flux, fin: Instant::now() + Duration::from_secs(IA_LECTURE_S) }
    }

    fn reste(&self) -> io::Result<Option<Duration>> {
        let reste = self.fin.saturating_duration_since(Instant::now());
        if reste.is_zero() { Err(ErrorKind::TimedOut.into()) } else { Ok(Some(reste)) }
    }
}

impl Read for AvantEcheance<'_> {
    fn read(&mut self, place: &mut [u8]) -> io::Result<usize> {
        self.flux.set_read_timeout(self.reste()?)?;
        self.flux.read(place)
    }
}

impl Write for AvantEcheance<'_> {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.flux.set_write_timeout(self.reste()?)?;
        self.flux.write(octets)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
