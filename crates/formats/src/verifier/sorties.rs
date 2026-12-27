use regie_langues::dit;
use super::bibliotheque::{jour, lien};
use super::finition::entre;
use super::{noms_courts, refus};
use crate::{bornes::*, Chiffres, Erreur, Fiche, Id, Reseau};
use std::collections::{BTreeMap, BTreeSet};

/// Le numéro d'une publication, tel que Régie l'a rendu.
const NUMERO_CARACTERES: usize = 120;

/// « 2026-12-25T10:30:00Z », et cet instant existe.
pub(super) fn instant(texte: &str) -> Result<(), Erreur> {
    let heure = |t: &str| {
        let b = t.as_bytes();
        let nombre = |de: usize| t.get(de..de + 2).filter(|n| n.bytes().all(|o| o.is_ascii_digit())).and_then(|n| n.parse::<u32>().ok());
        b.len() == 10 && b[0] == b'T' && b[3] == b':' && b[6] == b':' && b[9] == b'Z' && nombre(1).is_some_and(|h| h < 24) && nombre(4).is_some_and(|m| m < 60) && nombre(7).is_some_and(|s| s < 60)
    };
    match (texte.get(..10), texte.get(10..)) {
        (Some(date), Some(reste)) if jour(date) && heure(reste) => Ok(()),
        _ => Err(refus(dit!("Cette date n'existe pas."))),
    }
}

pub(super) fn planifier(reseaux: &BTreeSet<Reseau>, le: Option<&str>) -> Result<(), Erreur> {
    au_moins_un(reseaux.len())?;
    le.map_or(Ok(()), instant)
}

/// Des réponses de l'utilisateur, au plus une par publication.
pub(super) fn relier(choix: &BTreeMap<String, Option<Id>>) -> Result<(), Erreur> {
    if choix.is_empty() {
        return Err(refus(dit!("Choisis au moins une publication à relier.")));
    }
    if choix.len() > PUBLICATIONS_MAX || choix.keys().any(|cle| cle.is_empty() || cle.len() > NUMERO_CARACTERES) {
        return Err(refus(dit!("C'est trop de publications d'un coup.")));
    }
    Ok(())
}

pub(super) fn constater(le: Option<&str>, liens: &BTreeMap<Reseau, String>) -> Result<(), Erreur> {
    au_moins_un(liens.len())?;
    le.map_or(Ok(()), instant)?;
    liens.values().try_for_each(|adresse| lien(adresse))
}

fn au_moins_un(reseaux: usize) -> Result<(), Erreur> {
    if reseaux == 0 { Err(refus(dit!("Choisis au moins un réseau."))) } else { Ok(()) }
}

pub(super) fn chiffres(le: &str, chiffres: &Chiffres) -> Result<(), Erreur> {
    instant(le)?;
    if *chiffres == Chiffres::default() {
        return Err(refus(dit!("Note au moins un chiffre.")));
    }
    if tient(chiffres) { Ok(()) } else { Err(refus(dit!("L'un de ces chiffres est impossible. Vérifie-le, puis recommence."))) }
}

fn tient(m: &Chiffres) -> bool {
    [m.vues, m.jaime, m.commentaires, m.partages, m.enregistrements].into_iter().flatten().all(|n| n <= CHIFFRE_MAX)
        && m.temps_moyen_s.is_none_or(|s| entre(s, 0.0, INSTANT_MAX_S))
        && m.partis_avant_3_s.is_none_or(|p| entre(p, 0.0, 100.0))
}

/// Des plafonds seulement : un fichier retouché à la main se lit encore.
pub(super) fn tiennent(fiche: &Fiche) -> bool {
    let releves = || fiche.sorties.values().flat_map(|s| &s.releves);
    fiche.sorties.values().all(|s| s.releves.len() <= RELEVES_MAX && s.lien.chars().count() <= LIEN_CARACTERES)
        && noms_courts(fiche.sorties.values().flat_map(|s| s.prevue_le.iter().chain(&s.sortie_le)).chain(releves().map(|r| &r.le)))
        && releves().all(|r| tient(&r.chiffres))
}
