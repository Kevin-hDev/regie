//! Le banc : les vraies commandes derrière une adresse locale, pour essayer les écrans sans fenêtre. Jamais livré.
mod flux;
mod reponse;
mod routes;

pub use routes::Banc;

use http_body_util::{BodyExt, Limited};
use hyper::body::Incoming;
use hyper::header::CONTENT_LENGTH;
use hyper::service::service_fn;
use hyper::Request;
use hyper_util::rt::{TokioIo, TokioTimer};
use reponse::{vide, Sortie};
use std::convert::Infallible;
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

/// Flux d'événements compris : au-delà, les connexions attendent leur tour.
const CONNEXIONS_MAX: usize = 64;
const CORPS_MAX: usize = 32 * 1024 * 1024;

pub fn ecouter_sur(port: u16) -> io::Result<(TcpListener, u16)> {
    let ecoute = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    ecoute.set_nonblocking(true)?;
    let port = ecoute.local_addr()?.port();
    Ok((ecoute, port))
}

/// Répond jusqu'à la fin du processus.
pub fn servir(ecoute: TcpListener, banc: Arc<Banc>) -> io::Result<()> {
    tokio::runtime::Builder::new_multi_thread().enable_all().build()?.block_on(async {
        let ecoute = tokio::net::TcpListener::from_std(ecoute)?;
        let places = Arc::new(Semaphore::new(CONNEXIONS_MAX));
        loop {
            let place = places.clone().acquire_owned().await.map_err(io::Error::other)?;
            let (connexion, _) = ecoute.accept().await?;
            let banc = banc.clone();
            tokio::spawn(async move {
                let service = service_fn(move |demande| recevoir(banc.clone(), demande));
                // La connexion reste ouverte : une par affiche, 2 000 vidéos défilées épuiseraient les ports de la machine. Les noms d'en-têtes gardent leurs majuscules.
                let suite = hyper::server::conn::http1::Builder::new().title_case_headers(true).timer(TokioTimer::new()).serve_connection(TokioIo::new(connexion), service).await;
                if let Err(cause) = suite {
                    eprintln!("demande interrompue : {cause}");
                }
                drop(place);
            });
        }
    })
}

async fn recevoir(banc: Arc<Banc>, demande: Request<Incoming>) -> Result<Sortie, Infallible> {
    let (tete, corps) = demande.into_parts();
    if !banc.admise(&tete.headers) {
        return Ok(vide(403));
    }
    let annonce = tete.headers.get(CONTENT_LENGTH).and_then(|v| v.to_str().ok()?.parse::<usize>().ok());
    if annonce.is_some_and(|n| n > CORPS_MAX) {
        return Ok(vide(413));
    }
    let corps = match tokio::time::timeout(Duration::from_secs(10), Limited::new(corps, CORPS_MAX).collect()).await {
        Ok(Ok(lu)) => lu.to_bytes(),
        Ok(Err(cause)) => return Ok(vide(if cause.is::<http_body_util::LengthLimitError>() { 413 } else { 400 })),
        Err(_) => return Ok(vide(408)),
    };
    Ok(tokio::task::spawn_blocking(move || banc.traiter(&tete, corps)).await.unwrap_or_else(|cause| {
        eprintln!("demande non finie : {cause}");
        vide(500)
    }))
}
