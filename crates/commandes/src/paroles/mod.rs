//! Ce qui est dit dans une vidéo : l'écouter, le montrer, le corriger, l'emporter. Rien ne quitte l'ordinateur.
mod corriger;
mod ecouter;
mod entendre;
mod exporter;
mod garder;
mod instants;
mod lire;
mod raccourcir;
mod son;
mod sous_titres;
mod voir;

pub(crate) use corriger::corriger;
pub(crate) use ecouter::ecouter;
pub(crate) use entendre::entendre;
pub(crate) use exporter::exporter;
pub(crate) use instants::mots_de;
pub(crate) use garder::{chemin, en_ordre, en_texte, lire, modifiables, phrase_changee, place, trace, Geste};
pub(crate) use raccourcir::raccourcir;
pub(crate) use sous_titres::ecrire as en_sous_titres;
pub(crate) use voir::voir;

#[cfg(all(test, unix))]
pub(crate) use ecouter::Ecoute;
#[cfg(all(test, unix))]
pub(crate) use lire::lire as lire_l_ecoute;
