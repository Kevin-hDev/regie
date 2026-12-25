//! `GET /evenements` : le flux que lit `EventSource`.
use crate::reponse::{vide, Corps, Sortie};
use hyper::body::Bytes;
use hyper::Response;
use std::sync::Mutex;
use tokio::sync::mpsc::{channel, Sender};

const ABONNES_MAX: usize = 32;
const EN_ATTENTE_MAX: usize = 256;

#[derive(Default)]
pub(crate) struct Flux(Mutex<Vec<Sender<Bytes>>>);

impl Flux {
    /// `nom` vide : un message sans nom. Un abonné parti ou qui ne lit plus est retiré.
    pub(crate) fn annoncer(&self, nom: &str, donnees: &str) {
        let tete = if nom.is_empty() { String::new() } else { format!("event: {nom}\n") };
        let message = Bytes::from(format!("{tete}data: {donnees}\n\n"));
        self.0.lock().unwrap_or_else(|e| e.into_inner()).retain(|a| a.try_send(message.clone()).is_ok());
    }

    /// Abonné avant que l'en-tête parte : qui l'a lu ne manque plus aucune annonce.
    pub(crate) fn suivre(&self) -> Sortie {
        let mut abonnes = self.0.lock().unwrap_or_else(|e| e.into_inner());
        abonnes.retain(|a| !a.is_closed());
        if abonnes.len() >= ABONNES_MAX {
            return vide(503);
        }
        let (envoi, reception) = channel(EN_ATTENTE_MAX);
        abonnes.push(envoi);
        let mut reponse = Response::new(Corps::Flux(reception));
        let entetes = reponse.headers_mut();
        entetes.insert("content-type", hyper::header::HeaderValue::from_static("text/event-stream"));
        entetes.insert("cache-control", hyper::header::HeaderValue::from_static("no-store"));
        reponse
    }
}
