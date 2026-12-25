//! Qui agit : l'utilisateur, sauf pendant une demande venue de la porte des IA.
//! Propre au fil : une action de l'utilisateur au même moment, sur un autre fil, reste à lui.
use regie_formats::Auteur;
use std::cell::Cell;

thread_local! {
    static AUTEUR: Cell<Auteur> = const { Cell::new(Auteur::Utilisateur) };
}

pub(crate) fn auteur() -> Auteur {
    AUTEUR.get()
}

/// Tant qu'elle vit, ce que ce fil écrit porte la marque d'une IA. Panique comprise, elle rend l'auteur d'avant.
#[must_use]
pub(crate) struct AuNomDeLIa(Auteur);

pub(crate) fn au_nom_de_l_ia() -> AuNomDeLIa {
    AuNomDeLIa(AUTEUR.replace(Auteur::Ia))
}

impl Drop for AuNomDeLIa {
    fn drop(&mut self) {
        AUTEUR.set(self.0);
    }
}
