use regie_langues::dit;
use super::finition::entre;
use super::{message, nom, noms_courts, refus};
use crate::{bornes::*, Compte, Consigne, ControleNote, Erreur, Lecon, Limites, Passage, Sujet, Taille, Verdict, Verification};
use std::collections::HashSet;

fn taille(t: &Taille) -> bool {
    [t.largeur, t.hauteur].iter().all(|c| (COTE_MIN..=COTE_MAX).contains(c))
}

fn limites(l: &Limites) -> bool {
    let durees = [l.duree_min_s, l.duree_max_s].into_iter().flatten().all(|d| entre(d, 0.0, INSTANT_MAX_S));
    let dans_l_ordre = l.duree_min_s.zip(l.duree_max_s).is_none_or(|(min, max)| min < max);
    l.taille.as_ref().is_none_or(taille) && durees && dans_l_ordre && l.legende_max.is_none_or(|m| (1..=LEGENDE_CARACTERES as u32).contains(&m))
}

fn fige(secondes: f64) -> bool {
    entre(secondes, FIGE_MIN_S, FIGE_MAX_S)
}

pub(super) fn comptes(comptes: &[Compte]) -> Result<(), Erreur> {
    if comptes.len() > COMPTES_MAX {
        return Err(refus(&dit!("{COMPTES_MAX} comptes au plus.")));
    }
    let mut vus = HashSet::new();
    for compte in comptes {
        nom(&compte.nom, dit!("Le nom du compte"))?;
        if !vus.insert(&compte.id) {
            return Err(refus(dit!("Deux comptes portent le même identifiant.")));
        }
        if compte.autre.chars().count() > NOM_CARACTERES || compte.autre.chars().any(char::is_control) {
            return Err(refus(&dit!("Le nom de l'autre réseau est trop long, ou contient un caractère interdit. {NOM_CARACTERES} caractères au plus.")));
        }
        if !compte.reseaux.values().all(limites) {
            return Err(refus(&dit!("Une taille va de {COTE_MIN} à {COTE_MAX} points, une durée minimale reste sous la durée maximale, et une légende a {LEGENDE_CARACTERES} caractères au plus.")));
        }
        let son = &compte.son;
        if !entre(son.lufs, LUFS_MIN, LUFS_MAX) || !entre(son.ecart, LUFS_ECART_MIN, LUFS_ECART_MAX) || !entre(son.crete_max_db, CRETE_MIN_DB, CRETE_MAX_DB) {
            return Err(refus(&dit!("Volume de {LUFS_MIN} à {LUFS_MAX} LUFS, à {LUFS_ECART_MAX} près au plus, et crête de {CRETE_MIN_DB} à {CRETE_MAX_DB} dB.")));
        }
        if !compte.heure.as_deref().is_none_or(heure) {
            return Err(refus(dit!("Une heure s'écrit 18:30, de 00:00 à 23:59.")));
        }
        if !compte.fige_s.is_none_or(fige) {
            return Err(refus(&dit!("Un passage figé se signale à partir de {FIGE_MIN_S} à {FIGE_MAX_S} secondes.")));
        }
    }
    Ok(())
}

/// `HH:MM`, sur 24 heures.
fn heure(texte: &str) -> bool {
    let nombre = |ici: &str, max: u8| ici.len() == 2 && ici.bytes().all(|c| c.is_ascii_digit()) && ici.parse::<u8>().is_ok_and(|n| n <= max);
    texte.split_once(':').is_some_and(|(heures, minutes)| nombre(heures, 23) && nombre(minutes, 59))
}

pub(super) fn consigne(consigne: &Consigne) -> Result<(), Erreur> {
    message(&consigne.phrase)?;
    if consigne.exemple.as_ref().is_some_and(|e| !entre(e.instant_s, 0.0, INSTANT_MAX_S)) {
        return Err(refus(dit!("Cette seconde n'existe pas dans la vidéo.")));
    }
    match consigne.verification {
        Verification::Fige { des_s } if !fige(des_s) => Err(refus(&dit!("Un passage figé se compte de {FIGE_MIN_S} à {FIGE_MAX_S} secondes."))),
        _ => Ok(()),
    }
}

pub(super) fn jugement(sujet: &Sujet, verdict: Option<Verdict>, raison: Option<&str>) -> Result<(), Erreur> {
    let permis = match verdict {
        Some(Verdict::Bon | Verdict::Present) => sujet.se_regarde(),
        Some(Verdict::Ecarte) => sujet.s_ecarte(),
        None => true,
    };
    if !permis {
        return Err(refus(dit!("Ce point ne se décide pas ainsi : règle ce qu'il signale.")));
    }
    match raison {
        Some(_) if verdict != Some(Verdict::Ecarte) => Err(refus(dit!("Une raison ne se note que pour un point écarté."))),
        Some(texte) if texte.chars().count() > NOM_CARACTERES => Err(refus(&dit!("Cette raison est trop longue : {NOM_CARACTERES} caractères au plus."))),
        Some(texte) => message(texte),
        None => Ok(()),
    }
}

pub(super) fn passage(p: &Passage) -> Result<(), Erreur> {
    if entre(p.debut_s, 0.0, INSTANT_MAX_S) && entre(p.fin_s, 0.0, INSTANT_MAX_S) && p.debut_s < p.fin_s { Ok(()) } else { Err(refus(dit!("Ce passage n'existe pas dans la vidéo."))) }
}

/// Des plafonds seulement, comme le reste de la fiche.
pub(super) fn tient(note: &ControleNote) -> bool {
    let textes = note.decisions.iter().flat_map(|d| [&d.pour, &d.le].into_iter().chain(&d.raison));
    note.decisions.len() <= DECISIONS_MAX && note.voulus.len() <= FIGES_MAX && noms_courts(textes)
}

/// Ceux de l'atelier.
pub(super) fn tiennent(comptes: &[Compte], lecons: &[Lecon]) -> bool {
    comptes.len() <= COMPTES_MAX
        && lecons.len() <= LECONS_MAX
        && noms_courts(comptes.iter().flat_map(|c| [&c.nom, &c.autre]).chain(lecons.iter().map(|l| &l.creee_le)))
        && lecons.iter().all(|l| l.consigne.phrase.chars().count() <= RETOUR_CARACTERES)
}
