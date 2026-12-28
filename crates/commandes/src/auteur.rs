//! Qui agit : l'utilisateur, sauf pendant une demande venue de la porte des IA ; et dans quel lot, si l'IA en envoie un.
//! Propre au fil : une action de l'utilisateur au même moment, sur un autre fil, reste à lui.
use regie_formats::{Auteur, Id};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

/// Des actions envoyées ensemble : elles s'annulent ensemble.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Lot {
    pub id: Id,
    /// Ce que l'historique en dit.
    pub nom: String,
}

#[derive(Clone)]
pub(crate) struct Agissant {
    auteur: Auteur,
    lot: Option<Lot>,
}

/// Au bout du nom d'un texte ou d'une image que Régie garde, avant le point : une IA l'a fait. Sans elle, il est à l'utilisateur.
pub(crate) const DE_L_IA: &str = "-ia";

thread_local! {
    static AGISSANT: RefCell<Agissant> = const { RefCell::new(Agissant { auteur: Auteur::Utilisateur, lot: None }) };
}

pub(crate) fn auteur() -> Auteur {
    AGISSANT.with_borrow(|a| a.auteur)
}

pub(crate) fn lot() -> Option<Lot> {
    AGISSANT.with_borrow(|a| a.lot.clone())
}

/// À donner au fil d'un travail : ce qu'il écrira plus tard est à qui l'a demandé.
pub(crate) fn qui_agit() -> Agissant {
    AGISSANT.with_borrow(Agissant::clone)
}

impl Agissant {
    pub(crate) fn tenir(self) -> Tenu {
        Tenu(Some(AGISSANT.replace(self)))
    }
}

/// Tant qu'il vit, ce que ce fil écrit porte cette marque. Panique comprise, il rend celle d'avant.
#[must_use]
pub(crate) struct Tenu(Option<Agissant>);

pub(crate) fn au_nom_de_l_ia(lot: Option<Lot>) -> Tenu {
    Agissant { auteur: Auteur::Ia, lot }.tenir()
}

impl Drop for Tenu {
    fn drop(&mut self) {
        if let Some(avant) = self.0.take() {
            AGISSANT.set(avant);
        }
    }
}
