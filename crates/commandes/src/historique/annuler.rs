//! Annuler et rétablir : une action, ou toutes celles d'un lot d'un seul geste.
use regie_langues::dit;
use super::basculer::{basculer, permise};
use super::dossiers::{annulee, de_l_ia, lieux, tete, Lieu};
use super::liste::{en_une_ligne, entree, entrees, lisibles, passee};
use super::Entree;
use crate::atelier::Atelier;
use crate::auteur::{auteur, Lot};
use crate::erreurs::refus;
use crate::etat::Sources;
use crate::horloge::maintenant;
use regie_formats::bornes::{ACTION_OCTETS, HISTORIQUE_OCTETS};
use regie_formats::{ActionPassee, CodeErreur, Erreur, Id};

fn rien_a_annuler() -> &'static str {
    dit!("Il n'y a plus rien à annuler.")
}
fn rien_a_retablir() -> &'static str {
    dit!("Il n'y a plus rien à rétablir.")
}

fn introuvable(phrase: &str) -> Erreur {
    refus(CodeErreur::Introuvable, phrase)
}

/// L'action de ce nom, ou `None` : ce nom est peut-être celui d'un lot.
fn designee(atelier: &Atelier, action: &Id) -> Result<Option<(Lieu, Entree)>, Erreur> {
    let lieu = lieux(&atelier.racine, None)?.into_iter().find(|lieu| lieu.id == *action);
    Ok(lieu.and_then(|lieu| entree(&atelier.racine, &lieu).map(|e| (lieu, e))))
}

/// `None` : la plus récente qui ne soit pas déjà annulée, avec tout son lot. `action` est le nom d'une action, ou d'un lot.
/// `siennes` : voir `permise`. `arreter` : ce qu'un lot a encore en route.
pub(crate) fn annuler(atelier: &mut Atelier, sources: &Sources, action: Option<Id>, siennes: bool, arreter: impl Fn(&Id) -> Option<Lot>) -> Result<ActionPassee, Erreur> {
    let (lieu, entree) = match action {
        Some(action) => match designee(atelier, &action)? {
            Some(trouvee) => trouvee,
            None => return annuler_le_lot(atelier, sources, &action, siennes, arreter),
        },
        None => {
            let faites = lieux(&atelier.racine, None)?.into_iter().filter(|lieu| annulee(&atelier.racine, lieu).is_none() && (!siennes || de_l_ia(&atelier.racine, lieu)));
            let derniere = entrees(&atelier.racine, faites, HISTORIQUE_OCTETS).find(|(_, e)| e.annulee.is_none());
            let (lieu, entree) = derniere.ok_or_else(|| introuvable(rien_a_annuler()))?;
            if let Some(lot) = &entree.lot {
                return annuler_le_lot(atelier, sources, &lot.id, siennes, arreter);
            }
            (lieu, entree)
        }
    };
    if entree.annulee.is_some() {
        return Err(introuvable(dit!("Cette action est déjà annulée.")));
    }
    basculer(atelier, sources, lieu, entree, siennes)
}

/// `None` : la dernière annulée, avec tout son lot.
pub(crate) fn retablir(atelier: &mut Atelier, sources: &Sources, action: Option<Id>, siennes: bool) -> Result<ActionPassee, Erreur> {
    let rien = || introuvable(rien_a_retablir());
    let (lieu, entree) = match action {
        Some(action) => match designee(atelier, &action)? {
            Some(trouvee) => trouvee,
            None => return basculer_le_lot(atelier, sources, &action, siennes, true),
        },
        None => {
            let annulees = lieux(&atelier.racine, None)?.into_iter().filter_map(|lieu| Some((tete(&atelier.racine, &lieu).filter(|e| permise(e, siennes))?.annulee?, lieu)));
            let (_, lieu) = annulees.max_by(|a, b| a.0.cmp(&b.0)).ok_or_else(rien)?;
            let entree = entree(&atelier.racine, &lieu).ok_or_else(rien)?;
            if let Some(lot) = &entree.lot {
                return basculer_le_lot(atelier, sources, &lot.id, siennes, true);
            }
            (lieu, entree)
        }
    };
    if entree.annulee.is_none() {
        return Err(introuvable(dit!("Cette action n'est pas annulée : il n'y a rien à rétablir.")));
    }
    basculer(atelier, sources, lieu, entree, siennes)
}

/// Les actions d'un lot, sans ce qu'elles défont ; la plus récente d'abord.
fn du_lot(atelier: &Atelier, lot: &Id) -> Result<Vec<(Lieu, Entree)>, Erreur> {
    let siennes = lieux(&atelier.racine, None)?.into_iter().filter_map(|lieu| tete(&atelier.racine, &lieu).map(|tete| (lieu, tete)));
    Ok(siennes.filter(|(_, tete)| tete.lot.as_ref().is_some_and(|l| l.id == *lot)).collect())
}

/// Ce lot, sur une ligne : de quoi l'annoncer. `None` : rien de ce qu'il a fait ne s'annule.
pub(crate) fn lot_en_une_ligne(atelier: &Atelier, lot: &Lot) -> Result<Option<ActionPassee>, Erreur> {
    let actions: Vec<ActionPassee> = du_lot(atelier, &lot.id)?.iter().map(|(_, tete)| passee(tete, true)).collect();
    Ok(en_une_ligne(lot, &actions))
}

/// Ce qu'il a lancé s'arrête d'abord : fini après coup, un travail se noterait sous un lot déjà annulé.
fn annuler_le_lot(atelier: &mut Atelier, sources: &Sources, lot: &Id, siennes: bool, arreter: impl Fn(&Id) -> Option<Lot>) -> Result<ActionPassee, Erreur> {
    if let Some(arrete) = arreter(lot) {
        if du_lot(atelier, lot)?.iter().all(|(_, tete)| tete.annulee.is_some()) {
            return Ok(ActionPassee { id: arrete.id, le: maintenant(), quoi: arrete.nom, video: None, par: auteur(), annulable: false, annulee: true });
        }
    }
    basculer_le_lot(atelier, sources, lot, siennes, false)
}

/// Une action après l'autre, chacune entière. Celles qui ont changé depuis restent comme elles sont, et n'empêchent pas les autres.
/// Coupé au milieu, le reste du lot se bascule encore.
fn basculer_le_lot(atelier: &mut Atelier, sources: &Sources, lot: &Id, siennes: bool, annulees: bool) -> Result<ActionPassee, Erreur> {
    let mut visees: Vec<(Lieu, Entree)> = du_lot(atelier, lot)?.into_iter().filter(|(_, tete)| tete.annulee.is_some() == annulees).collect();
    // Rétablir remonte le temps dans l'autre sens : la dernière annulée d'abord. Sinon, elles gardent l'ordre de l'historique.
    visees.sort_by(|a, b| b.1.annulee.cmp(&a.1.annulee));
    let nom = visees.first().and_then(|(_, tete)| tete.lot.clone()).ok_or_else(|| introuvable(dit!("Cette action n'est plus dans l'historique.")))?;
    let (total, mut faites, mut echec, mut raison) = (visees.len(), Vec::new(), None, dit!("le reste a changé depuis"));
    visees.truncate(lisibles(&atelier.racine, visees.iter().map(|(lieu, _)| lieu), ACTION_OCTETS));
    if visees.len() < total {
        raison = dit!("la suite a échoué, recommence");
    }
    for (lieu, _) in visees {
        let Some(entree) = entree(&atelier.racine, &lieu) else { continue };
        match basculer(atelier, sources, lieu, entree, siennes) {
            Ok(faite) => faites.push(faite),
            Err(refusee) if matches!(refusee.code, CodeErreur::ChangeAilleurs | CodeErreur::DemandeInvalide | CodeErreur::Introuvable) => echec = Some(refusee),
            // Le disque a lâché : les suivantes échoueraient aussi.
            Err(panne) => {
                echec = Some(panne);
                raison = dit!("la suite a échoué, recommence");
                break;
            }
        }
    }
    let Some(mut ligne) = en_une_ligne(&nom, &faites) else {
        return Err(echec.unwrap_or_else(|| introuvable(if annulees { rien_a_retablir() } else { rien_a_annuler() })));
    };
    if faites.len() < total {
        ligne.quoi = dit!("{} ({} sur {total}, {raison})", nom.nom, faites.len());
    }
    Ok(ligne)
}
