//! Une connexion qui ne tient pas sa place pour rien : coupée si le téléphone ne prend plus rien, et sans reste après.
use std::future::Future;
use std::io::{self, IoSlice};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tokio::time::{sleep, Sleep};

pub(crate) struct Connexion {
    flux: TcpStream,
    blocage_max: Duration,
    /// En route depuis que le téléphone ne prend plus rien.
    bloquee: Option<Pin<Box<Sleep>>>,
    finie: bool,
}

impl Connexion {
    pub(crate) fn new(flux: TcpStream, blocage_max: Duration) -> Self {
        Self { flux, blocage_max, bloquee: None, finie: false }
    }

    fn surveiller<T>(&mut self, contexte: &mut Context<'_>, ecrit: Poll<io::Result<T>>) -> Poll<io::Result<T>> {
        if ecrit.is_ready() {
            self.bloquee = None;
            return ecrit;
        }
        let duree = self.blocage_max;
        let attente = self.bloquee.get_or_insert_with(|| Box::pin(sleep(duree)));
        attente.as_mut().poll(contexte).map(|()| Err(io::ErrorKind::TimedOut.into()))
    }
}

impl AsyncRead for Connexion {
    fn poll_read(mut self: Pin<&mut Self>, contexte: &mut Context<'_>, place: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.flux).poll_read(contexte, place)
    }
}

impl AsyncWrite for Connexion {
    fn poll_write(mut self: Pin<&mut Self>, contexte: &mut Context<'_>, octets: &[u8]) -> Poll<io::Result<usize>> {
        let ecrit = Pin::new(&mut self.flux).poll_write(contexte, octets);
        self.surveiller(contexte, ecrit)
    }

    fn poll_write_vectored(mut self: Pin<&mut Self>, contexte: &mut Context<'_>, octets: &[IoSlice<'_>]) -> Poll<io::Result<usize>> {
        let ecrit = Pin::new(&mut self.flux).poll_write_vectored(contexte, octets);
        self.surveiller(contexte, ecrit)
    }

    fn is_write_vectored(&self) -> bool {
        self.flux.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, contexte: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.flux).poll_flush(contexte)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, contexte: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.finie = true;
        Pin::new(&mut self.flux).poll_shutdown(contexte)
    }
}

/// Coupée avant la fin : sans ceci, le système garderait la connexion et continuerait d'envoyer ce qu'il a en réserve après la fermeture.
impl Drop for Connexion {
    fn drop(&mut self) {
        if !self.finie {
            match self.flux.set_zero_linger() {
                // Le téléphone a raccroché le premier : plus rien à couper.
                Err(panne) if panne.kind() != io::ErrorKind::InvalidInput => eprintln!("connexion de l'envoi mal coupée : {:?}", panne.kind()),
                _ => {}
            }
        }
    }
}
