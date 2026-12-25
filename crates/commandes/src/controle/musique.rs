//! La musique est décidée, posée, et on a le droit de la publier.
use super::faits::Faits;
use super::Trouve;
use regie_formats::{Alerte, ChoixMusique, Constat};

/// Ce qui empêche de publier. Content ID prévient d'une réclamation possible, sans l'interdire.
fn bloque(alerte: &Alerte) -> bool {
    match alerte {
        Alerte::ExpireBientot { .. } | Alerte::ContentId => false,
        // Seulement signalé tant que le fichier sert encore (`Faits::lire`).
        Alerte::FichierAbsent | Alerte::LicenceACompleter | Alerte::Expiree { .. } | Alerte::SansPreuve | Alerte::CreditIncomplet | Alerte::NonCommercial | Alerte::ModificationInterdite | Alerte::ReclamationOuverte => true,
    }
}

pub(super) fn musique(faits: &Faits<'_>) -> Vec<Trouve> {
    let choix = match faits.fiche.musique.choix {
        ChoixMusique::AChoisir => Some(Constat::MusiqueAChoisir),
        ChoixMusique::Ici => faits.a_poser().then_some(Constat::MusiqueAPoser),
        ChoixMusique::DejaDedans => faits.morceaux.is_empty().then_some(Constat::MorceauxInconnus),
        ChoixMusique::DansLeReseau | ChoixMusique::Sans => None,
    };
    let morceaux = faits.morceaux.iter().flat_map(|(id, morceau)| match morceau {
        None => vec![Constat::MorceauRetire { element: (*id).clone() }],
        Some(m) => m.alertes.iter().filter(|a| bloque(a)).map(|a| Constat::Morceau { element: (*id).clone(), titre: m.titre.clone(), alerte: a.clone() }).collect(),
    });
    choix.into_iter().chain(morceaux).map(|constat| (None, constat)).collect()
}
