//! Une réponse : des octets d'un bloc, ou le flux des annonces.
use hyper::body::{Body, Bytes, Frame, SizeHint};
use hyper::{Response, StatusCode};
use std::convert::Infallible;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::sync::mpsc::Receiver;

pub(crate) enum Corps {
    Plein(Option<Bytes>),
    Flux(Receiver<Bytes>),
}

pub(crate) type Sortie = Response<Corps>;

impl Body for Corps {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(mut self: Pin<&mut Self>, contexte: &mut Context<'_>) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        match &mut *self {
            Self::Plein(octets) => Poll::Ready(octets.take().map(|o| Ok(Frame::data(o)))),
            Self::Flux(annonces) => annonces.poll_recv(contexte).map(|a| a.map(|o| Ok(Frame::data(o)))),
        }
    }

    fn size_hint(&self) -> SizeHint {
        match self {
            Self::Plein(octets) => SizeHint::with_exact(octets.as_ref().map_or(0, Bytes::len) as u64),
            Self::Flux(_) => SizeHint::default(),
        }
    }
}

pub(crate) fn avec(statut: u16, entetes: &[(&str, String)], corps: Vec<u8>) -> Sortie {
    let mut reponse = Response::builder().status(statut);
    for (nom, valeur) in entetes {
        reponse = reponse.header(*nom, valeur);
    }
    let corps = (!corps.is_empty()).then(|| Bytes::from(corps));
    reponse.body(Corps::Plein(corps)).unwrap_or_else(|cause| {
        eprintln!("réponse mal formée : {cause}");
        vide(500)
    })
}

pub(crate) fn vide(statut: u16) -> Sortie {
    let mut reponse = Response::new(Corps::Plein(None));
    *reponse.status_mut() = StatusCode::from_u16(statut).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    reponse
}
