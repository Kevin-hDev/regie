//! Les dossiers de vidéos de l'utilisateur : les relever, les ajouter, les relire. Rien n'y est jamais écrit, sauf ce
//! qu'il y copie et les vidéos qu'il y crée.
mod ajouter;
mod copie_video;
mod copies;
mod copier;
mod creer;
mod depot;
mod dossier_video;
mod dupliquer;
mod endroit;
mod fil;
mod lieux;
mod nouvelles;
mod nuage;
mod proposition;
mod rangement;
mod rapprocher;
mod releve;
mod relire;
mod relire_seule;
mod reperes;
mod retraits;
mod sons;
mod terrain;

pub(crate) use ajouter::{ajouter, examiner};
pub(crate) use copie_video::dupliquer_la_video;
pub(crate) use copies::noter as noter_les_copies;
pub(crate) use copier::copier;
pub(crate) use creer::{creer, Projet, SCRIPT};
pub(crate) use depot::examiner as examiner_depot;
pub(crate) use dupliquer::{cloner, dupliquer, nommer, nommer_libre, Depart, Ecart};
pub(crate) use lieux::dossier_de_l_atelier;
pub(crate) use nouvelles::{choisir as choisir_le_dossier_des_nouvelles, montre as dossier_montre, sans_projet as dossier_sans_projet};
pub(crate) use retraits::{rendre as rendre_sons, retirer as retirer_sons, Retires};
pub(crate) use nuage::dans_le_nuage;
pub(crate) use fil::{par_repere, Perdu};
pub(crate) use rapprocher::a_regarder;
pub(crate) use reperes::Reperes;
pub(crate) use terrain::{Place, Terrain};
pub(crate) use releve::{lignee, relatif, relever, Fichier, Trace, ENTREES_MAX, MARQUE_MEDIAS, MEDIAS, NIVEAUX_MAX};
pub(crate) use relire::{relire, retrouver};
pub(crate) use relire_seule::{relire_seule, un_dossier_attend, Relecture};
pub(crate) use sons::{Lus, Sons};

#[cfg(test)]
pub(crate) use releve::PENDANT;
