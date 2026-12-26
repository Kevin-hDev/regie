//! Ce qu'une lecture change dans la fiche d'une vidéo. Seul ce qui a bougé chez Metricool depuis la lecture d'avant s'écrit : une correction de l'utilisateur reste.
use super::rapprochement::autre_lien;
use crate::horloge::{maintenant, nouvel_id};
use crate::sorties::ranger;
use regie_formats::bornes::RELEVES_MAX;
use regie_formats::{Auteur, Chiffres, Etape, EtatPublication, Fiche, PublicationLue, PublicationReseau, Releve, Sortie};

/// `avant` : la même publication à la lecture d'avant ; None : elle vient d'être reliée, tout s'écrit.
pub(super) fn reporter(fiche: &mut Fiche, avant: Option<&PublicationLue>, lue: &PublicationLue) {
    for (reseau, ici) in &lue.reseaux {
        let ancien = avant.and_then(|a| Some((a.le.as_str(), a.reseaux.get(reseau)?)));
        if fiche.sorties.get(reseau).is_some_and(|sortie| autre_lien(*reseau, sortie, ici)) {
            continue;
        }
        let sortie = fiche.sorties.entry(*reseau).or_default();
        match ici.etat {
            EtatPublication::Programmee if sortie.sortie_le.is_none() && ancien.is_none_or(|(le, a)| le != lue.le || a.etat != ici.etat) => sortie.prevue_le = Some(lue.le.clone()),
            EtatPublication::EnLigne if ancien.is_none_or(|(_, a)| a.etat != ici.etat || a.lien != ici.lien) => mettre_en_ligne(sortie, lue, ici),
            _ => {}
        }
        let neufs = ici.chiffres.filter(|c| ancien.is_none_or(|(_, a)| a.chiffres != Some(*c)));
        if let Some(chiffres) = neufs.filter(|_| sortie.sortie_le.is_some()) {
            relever(sortie, chiffres);
        }
    }
    ranger(fiche);
}

/// Toutes ses publications reportées, plus rien n'attend : elle a sa place parmi les vidéos en ligne.
pub(super) fn classer(avant: &Fiche, fiche: &mut Fiche) {
    if !toute_en_ligne(avant) && toute_en_ligne(fiche) && matches!(fiche.etape, Etape::ATrier | Etape::EnCours { .. }) {
        fiche.etape = Etape::Publiee;
    }
}

fn toute_en_ligne(fiche: &Fiche) -> bool {
    let mut sorties = fiche.sorties.values().filter(|s| s.sortie_le.is_some() || s.prevue_le.is_some()).peekable();
    sorties.peek().is_some() && sorties.all(|s| s.sortie_le.is_some())
}

fn mettre_en_ligne(sortie: &mut Sortie, lue: &PublicationLue, ici: &PublicationReseau) {
    if sortie.sortie_le.is_none() {
        // Metricool garde l'heure voulue ; une horloge en retard la croirait encore à venir.
        sortie.sortie_le = Some(lue.le.clone().min(maintenant()));
    }
    if sortie.lien.is_empty() {
        sortie.lien.clone_from(&ici.lien);
    }
}

/// Un relevé par jour, compté en temps universel : une lecture de plus dans la journée corrige celui du matin.
fn relever(sortie: &mut Sortie, chiffres: Chiffres) {
    let le = maintenant();
    let plein = sortie.releves.len() >= RELEVES_MAX;
    match sortie.releves.last_mut() {
        Some(dernier) if dernier.chiffres == chiffres => {}
        Some(dernier) if dernier.par == Auteur::Metricool && (plein || dernier.le.get(..10) == le.get(..10)) => (dernier.le, dernier.chiffres) = (le, chiffres),
        _ if plein => {}
        _ => sortie.releves.push(Releve { id: nouvel_id(), le, chiffres, par: Auteur::Metricool }),
    }
}

/// Retirée de Metricool avant de sortir. Une date changée par l'utilisateur dans Régie reste.
pub(super) fn deprogrammer(fiche: &mut Fiche, avant: &PublicationLue, lue: Option<&PublicationLue>) {
    for (reseau, ancien) in &avant.reseaux {
        let encore = lue.is_some_and(|l| l.reseaux.contains_key(reseau));
        if ancien.etat != EtatPublication::Programmee || encore {
            continue;
        }
        if let Some(sortie) = fiche.sorties.get_mut(reseau).filter(|s| s.sortie_le.is_none() && s.prevue_le.as_ref() == Some(&avant.le)) {
            sortie.prevue_le = None;
        }
    }
    ranger(fiche);
}

/// Reliée par erreur : ce que Régie avait écrit pour elle s'en va, ce que l'utilisateur a noté reste.
pub(super) fn detacher(fiche: &mut Fiche, lue: &PublicationLue) {
    for (reseau, ici) in &lue.reseaux {
        let Some(sortie) = fiche.sorties.get_mut(reseau).filter(|s| !autre_lien(*reseau, s, ici)) else { continue };
        sortie.releves.retain(|r| r.par != Auteur::Metricool);
        if sortie.releves.is_empty() && [&sortie.sortie_le, &sortie.prevue_le].into_iter().flatten().any(|le| *le == lue.le) {
            *sortie = Sortie::default();
        }
    }
    ranger(fiche);
}
