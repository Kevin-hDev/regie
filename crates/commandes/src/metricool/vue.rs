//! Ce que l'utilisateur et son IA voient de Metricool : ce qui attend leur réponse, et ce qui n'est pas parti.
use super::rapprochement::{est_partie, rapprocher, tient, Connue};
use crate::etat::Racines;
use crate::horloge::{date, millis};
use crate::recherche;
use crate::Regie;
use regie_formats::bornes::LEGENDE_CARACTERES;
use regie_formats::{CopieMetricool, Erreur, EtatPublication, Fiche, Id, MetricoolVu, PublicationLue, PublicationVue, Role};
use std::collections::HashMap;

/// Une publication ratée il y a plus longtemps ne se rattrape plus.
const RATEE_MS: u64 = 30 * 24 * 60 * 60 * 1000;
const ABREGE_CARACTERES: usize = 120;

/// Toutes les vidéos et leurs légendes, lues hors du verrou de l'état.
// ponytail: relit les légendes à chaque fois ; les garder en mémoire quand des milliers de vidéos le rendront lent.
pub(super) fn connues(regie: &Regie) -> Result<Vec<Connue>, Erreur> {
    let (fiches, sources) = {
        let mut etat = regie.etat()?;
        let sources = etat.sources();
        (etat.atelier(&regie.lieux.donnees)?.fiches.par_id.values().cloned().collect::<Vec<Fiche>>(), sources)
    };
    let mut racines = Racines::new(sources);
    let lire = |fiche: Fiche| {
        let commune = fiche.pieces.get(&Role::Legende).and_then(|piece| recherche::lire(&mut racines, &fiche, &piece.chemin));
        // Un fichier peut peser des Mo et des milliers de vidéos le désigner : au-delà d'une légende, rien n'est gardé.
        let commune = commune.map(|texte| texte.chars().take(LEGENDE_CARACTERES).collect::<String>());
        Connue::new(fiche, commune)
    };
    Ok(fiches.into_iter().map(lire).collect())
}

/// Son titre, sinon la première ligne de son texte.
pub(super) fn abrege(lue: &PublicationLue) -> String {
    let texte = if lue.titre.is_empty() { lue.texte.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default() } else { &lue.titre };
    let mut court: String = texte.chars().take(ABREGE_CARACTERES).collect();
    if court.len() < texte.len() {
        court.push('…');
    }
    court
}

fn une(cle: &str, lue: &PublicationLue, video: Option<Id>) -> PublicationVue {
    PublicationVue { publication: cle.to_owned(), le: lue.le.clone(), texte: abrege(lue), reseaux: lue.reseaux.clone(), video }
}

pub(super) fn composer(regie: &Regie, possible: bool, copie: Option<&CopieMetricool>) -> Result<MetricoolVu, Erreur> {
    let mut vu = MetricoolVu { possible, connecte: copie.is_some(), lu_le: None, a_relier: Vec::new(), pas_parties: Vec::new(), ecartees: 0 };
    let Some(copie) = copie else { return Ok(vu) };
    (vu.lu_le, vu.ecartees) = (copie.lu_le.clone(), copie.ecartees.len() as u32);
    if copie.publications.is_empty() {
        return Ok(vu);
    }
    let connues = connues(regie)?;
    let par_id: HashMap<&Id, &Fiche> = connues.iter().map(|c| (&c.fiche.id, &c.fiche)).collect();
    let propose = rapprocher(&connues, copie);
    let recente = date(millis().saturating_sub(RATEE_MS));
    for (cle, lue) in copie.publications.iter().filter(|(cle, _)| !copie.ecartees.contains(*cle)) {
        let reliee = copie.reliees.get(cle).and_then(|reliee| Some((reliee, *par_id.get(&reliee.video)?)));
        let ratee = lue.reseaux.iter().any(|(reseau, ici)| {
            let rattrapee = reliee.and_then(|(_, fiche)| fiche.sorties.get(reseau)).is_some_and(|s| s.sortie_le.is_some());
            ici.etat == EtatPublication::Echouee && !rattrapee
        });
        if ratee && lue.le > recente {
            vu.pas_parties.push(une(cle, lue, reliee.map(|(_, fiche)| fiche.id.clone())));
        }
        if est_partie(lue) && !reliee.is_some_and(|(reliee, fiche)| tient(fiche, reliee, lue)) {
            let video = propose.sures.get(cle).or_else(|| propose.proposees.get(cle));
            vu.a_relier.push(une(cle, lue, video.cloned()));
        }
    }
    for liste in [&mut vu.a_relier, &mut vu.pas_parties] {
        liste.sort_by(|a, b| b.le.cmp(&a.le));
    }
    Ok(vu)
}
