//! Reporter dans les fiches une lecture de Metricool, ou les réponses de l'utilisateur.
use super::lecture::Publications;
use super::rapprochement::{est_partie, rapprocher, tient};
use super::report::{deprogrammer, detacher, reporter};
use super::vue::{abrege, connues};
use super::{copie, dans_l_exemple, deconnecte, seul, voir};
use crate::erreurs::refus;
use crate::historique::Changement;
use crate::horloge::maintenant;
use crate::videos::fait;
use crate::Regie;
use regie_formats::{CodeErreur, CopieMetricool, Erreur, Evenement, Fiche, Id, MetricoolLu};
use std::collections::BTreeMap;

/// Une lecture, ou des réponses de l'utilisateur : les fiches d'abord, la copie ensuite. Coupé entre les deux, la lecture suivante refait le même report sans rien doubler.
pub(super) fn ranger(regie: &Regie, lues: Option<Publications>, choix: BTreeMap<String, Option<Id>>) -> Result<MetricoolLu, Erreur> {
    let garde = seul(regie);
    let mut copie = copie::lire(regie)?.ok_or_else(deconnecte)?;
    let (quoi, avant) = match lues {
        Some(lues) => {
            copie.lu_le = Some(maintenant());
            ("Lecture de Metricool", std::mem::replace(&mut copie.publications, lues))
        }
        None => ("Publications de Metricool reliées", copie.publications.clone()),
    };
    if let Some(inconnue) = choix.keys().find(|cle| !copie.publications.contains_key(*cle)) {
        return Err(refus(CodeErreur::Introuvable, &format!("La publication {inconnue} n'est plus chez Metricool. Relis-le, puis recommence.")));
    }
    let nouvelles = if choix.is_empty() { rapprocher(&connues(regie)?, &copie).sures } else { BTreeMap::new() };
    let nouvelles: BTreeMap<String, Option<Id>> = nouvelles.into_iter().map(|(cle, video)| (cle, Some(video))).chain(choix).collect();
    let (action, videos) = {
        let etat = &mut *regie.etat()?;
        // Entré dans l'exemple pendant la lecture : ses vidéos ne sont pas celles de Metricool.
        if etat.reglages.exemple.is_some() {
            return Err(dans_l_exemple());
        }
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let mut fiches = Fiches { lire: |id: &Id| atelier.video(id).cloned(), changees: BTreeMap::new() };
        reporter_tout(&mut fiches, &avant, &mut copie, &nouvelles)?;
        let changees = fiches.changees;
        let mut changements = Vec::new();
        for (id, fiche) in changees {
            if *atelier.video(&id)? != fiche {
                changements.push(Changement::Fiche(id, Some(Box::new(fiche))));
            }
        }
        let nombre = changements.len() as u32;
        (fait(atelier, quoi.into(), None, changements)?.action, nombre)
    };
    copie::garder(regie, &copie)?;
    drop(garde);
    if action.is_some() {
        regie.annonces.dire(Evenement::Videos { videos: None });
    }
    regie.annonces.dire(Evenement::Metricool);
    Ok(MetricoolLu { metricool: voir(regie)?, videos, action })
}

/// Les fiches en cours de changement : plusieurs publications peuvent toucher la même.
struct Fiches<L> {
    lire: L,
    changees: BTreeMap<Id, Fiche>,
}

impl<L: Fn(&Id) -> Result<Fiche, Erreur>> Fiches<L> {
    fn prendre(&mut self, id: &Id) -> Result<&mut Fiche, Erreur> {
        use std::collections::btree_map::Entry;
        Ok(match self.changees.entry(id.clone()) {
            Entry::Occupied(deja) => deja.into_mut(),
            Entry::Vacant(place) => place.insert((self.lire)(id)?),
        })
    }
}

fn reporter_tout<L: Fn(&Id) -> Result<Fiche, Erreur>>(fiches: &mut Fiches<L>, avant: &Publications, copie: &mut CopieMetricool, nouvelles: &BTreeMap<String, Option<Id>>) -> Result<(), Erreur> {
    for (cle, video) in std::mem::take(&mut copie.reliees) {
        let (ancienne, lue) = (avant.get(&cle), copie.publications.get(&cle));
        // Retirée de Régie depuis : sa publication attend une autre vidéo.
        let Ok(fiche) = fiches.prendre(&video) else { continue };
        if ancienne.or(lue).is_some_and(|l| tient(fiche, l)) {
            if let Some(ancienne) = ancienne {
                deprogrammer(fiche, ancienne, lue);
            }
            match (lue, nouvelles.get(&cle)) {
                (Some(lue), Some(choix)) if choix.as_ref() != Some(&video) => detacher(fiche, lue),
                (Some(lue), None) => reporter(fiche, ancienne, lue),
                _ => {}
            }
        }
        if lue.is_some() {
            copie.reliees.insert(cle, video);
        }
    }
    copie.ecartees.retain(|cle| copie.publications.contains_key(cle));
    for (cle, video) in nouvelles {
        let Some(lue) = copie.publications.get(cle) else { continue };
        let Some(video) = video else {
            copie.reliees.remove(cle);
            copie.ecartees.insert(cle.clone());
            continue;
        };
        if !est_partie(lue) {
            return Err(refus(CodeErreur::DemandeInvalide, &format!("« {} » n'est pas partie : il n'y a rien à relier.", abrege(lue))));
        }
        let fiche = fiches.prendre(video)?;
        reporter(fiche, None, lue);
        if !tient(fiche, lue) {
            return Err(refus(CodeErreur::DemandeInvalide, &format!("La vidéo choisie pour « {} » a déjà un autre lien sur ce réseau. Choisis-en une autre, ou mets cette publication de côté.", abrege(lue))));
        }
        copie.ecartees.remove(cle);
        copie.reliees.insert(cle.clone(), video.clone());
    }
    Ok(())
}
