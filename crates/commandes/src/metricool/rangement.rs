//! Reporter dans les fiches une lecture de Metricool, ou les réponses de l'utilisateur.
use regie_langues::dit;
use super::lecture::Publications;
use super::rapprochement::{a_pris_place, est_partie, notees, places, rapprocher, tient};
use super::report::{classer, deprogrammer, detacher, reporter};
use super::vue::{abrege, connues};
use super::{copie, dans_l_exemple, deconnecte, seul, voir};
use crate::erreurs::refus;
use crate::historique::Changement;
use crate::horloge::maintenant;
use crate::videos::fait;
use crate::Regie;
use regie_formats::{CodeErreur, CopieMetricool, Erreur, EtatPublication, Evenement, Fiche, Id, MetricoolLu, PublicationLue, Reliee};
use std::collections::{BTreeMap, BTreeSet};

/// Une lecture, ou des réponses de l'utilisateur : les fiches d'abord, la copie ensuite. Coupé entre les deux, la lecture suivante refait le même report sans rien doubler.
pub(super) fn ranger(regie: &Regie, lues: Option<Publications>, choix: BTreeMap<String, Option<Id>>) -> Result<MetricoolLu, Erreur> {
    let garde = seul(regie);
    let mut copie = copie::lire(regie)?.ok_or_else(deconnecte)?;
    let (quoi, avant) = match lues {
        Some(lues) => {
            let mut avant = std::mem::replace(&mut copie.publications, lues);
            // Première lecture depuis la connexion, peut-être à un autre compte : ce qui n'y est pas n'a pas été retiré pour autant.
            if copie.lu_le.replace(maintenant()).is_none() {
                avant.retain(|cle, _| copie.publications.contains_key(cle));
            }
            (dit!("Lecture de Metricool"), avant)
        }
        None => (dit!("Publications de Metricool reliées"), copie.publications.clone()),
    };
    if let Some(inconnue) = choix.keys().find(|cle| !copie.publications.contains_key(*cle)) {
        return Err(refus(CodeErreur::Introuvable, &dit!("La publication {inconnue} n'est plus chez Metricool. Relis Metricool, puis recommence.")));
    }
    let demandees = !choix.is_empty();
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
        reporter_tout(&mut fiches, &avant, &mut copie, &nouvelles, demandees)?;
        let changees = fiches.changees;
        let mut changements = Vec::new();
        for (id, mut fiche) in changees {
            let telle_quelle = atelier.video(&id)?;
            classer(telle_quelle, &mut fiche);
            if *telle_quelle != fiche {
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

/// Partie quelque part, ratée ailleurs : la mettre de côté ne tait que l'échec.
fn ratee_en_partie(lue: &PublicationLue) -> bool {
    est_partie(lue) && lue.reseaux.values().any(|ici| ici.etat == EtatPublication::Echouee)
}

/// `demandees` : l'utilisateur a choisi ces vidéos, il apprend pourquoi l'une ne va pas. Trouvées par Régie, celles qui ne vont pas l'attendent.
fn reporter_tout<L: Fn(&Id) -> Result<Fiche, Erreur>>(fiches: &mut Fiches<L>, avant: &Publications, copie: &mut CopieMetricool, nouvelles: &BTreeMap<String, Option<Id>>, demandees: bool) -> Result<(), Erreur> {
    // Une vidéo n'a qu'une place par réseau.
    let mut prises: BTreeSet<(Id, _)> = BTreeSet::new();
    for (cle, mut reliee) in std::mem::take(&mut copie.reliees) {
        let (ancienne, lue) = (avant.get(&cle), copie.publications.get(&cle));
        // Retirée de Régie depuis : sa publication attend une autre vidéo.
        let Ok(fiche) = fiches.prendre(&reliee.video) else { continue };
        if ancienne.or(lue).is_some_and(|l| tient(fiche, &reliee, l)) {
            if let Some(ancienne) = ancienne {
                deprogrammer(fiche, ancienne, lue);
            }
            match (lue, nouvelles.get(&cle)) {
                (Some(lue), Some(Some(video))) if *video != reliee.video => detacher(fiche, lue),
                (Some(lue), Some(None)) if !ratee_en_partie(lue) => detacher(fiche, lue),
                (Some(_), Some(Some(_))) | (None, _) => {}
                (Some(lue), choix) => {
                    if choix.is_none() {
                        reporter(fiche, ancienne, lue);
                        // Remise chez Metricool à la date d'avant : ce n'est pas une annulation.
                        if !tient(fiche, &reliee, lue) {
                            reliee.avant.clear();
                        }
                    }
                    prises.extend(places(lue).map(|reseau| (reliee.video.clone(), reseau)));
                }
            }
        }
        if lue.is_some() {
            copie.reliees.insert(cle, reliee);
        }
    }
    copie.ecartees.retain(|cle| copie.publications.contains_key(cle));
    for (cle, video) in nouvelles {
        let Some(lue) = copie.publications.get(cle) else { continue };
        let Some(video) = video else {
            if !ratee_en_partie(lue) {
                copie.reliees.remove(cle);
            }
            copie.ecartees.insert(cle.clone());
            continue;
        };
        if !est_partie(lue) {
            return Err(refus(CodeErreur::DemandeInvalide, &dit!("« {} » n'est pas partie : il n'y a rien à relier.", abrege(lue))));
        }
        let fiche = match fiches.prendre(video) {
            Err(_) if !demandees => continue,
            fiche => fiche?,
        };
        let mut avant = notees(fiche, lue);
        let libre = places(lue).all(|reseau| !prises.contains(&(video.clone(), reseau)));
        if libre {
            reporter(fiche, None, lue);
        }
        if !libre || !a_pris_place(fiche, lue) {
            if !demandees {
                continue;
            }
            return Err(refus(CodeErreur::DemandeInvalide, &dit!("La vidéo choisie pour « {} » a déjà une autre publication sur ce réseau. Choisis-en une autre, ou mets celle-ci de côté.", abrege(lue))));
        }
        let apres = notees(fiche, lue);
        avant.retain(|reseau, sortie| apres.get(reseau) != Some(sortie));
        prises.extend(places(lue).map(|reseau| (video.clone(), reseau)));
        copie.ecartees.remove(cle);
        copie.reliees.insert(cle.clone(), Reliee { video: video.clone(), avant });
    }
    Ok(())
}
