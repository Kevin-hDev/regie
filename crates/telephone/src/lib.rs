//! L'envoi au téléphone : une page et quelques fichiers sur le réseau local, le temps de les prendre. Ne connaît ni l'atelier, ni les actions.
mod code;
mod connexion;
mod fichiers;
mod page;
mod serveur;

#[cfg(test)]
mod essais;

pub use code::code;
pub use fichiers::Fichier;
pub use page::Legende;
pub use serveur::{adresse, servir, Envoi};
