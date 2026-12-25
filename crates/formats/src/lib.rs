//! Les données de Régie et la liste fermée de ce qu'on peut lui demander. Ne touche ni au disque, ni à l'écran.
mod actions;
mod atelier;
pub mod bornes;
mod erreurs;
mod etapes;
mod evenements;
mod fiche;
mod id;
mod ordinateur;
mod reponses;
mod retours;
mod verifier;
mod vues;

pub use actions::Action;
pub use atelier::*;
pub use erreurs::*;
pub use etapes::*;
pub use evenements::*;
pub use fiche::*;
pub use id::Id;
pub use ordinateur::*;
pub use reponses::*;
pub use retours::*;
pub use vues::*;
