//! Relire ce qui est sur le disque, reposer un changement dessus, puis écrire le tout ou rien.
use super::dehors::Dehors;
use super::dossiers::{annulees, Lieu};
use super::intention::{executer, Ecriture, Intention};
use super::{montages, paroles};
use super::retrait::{perd, retire};
use super::{json, trace_atelier, Changement, Defaire, Entree};
use crate::atelier::{self, lire_fiche_atelier, Atelier, PRINCIPAL};
use crate::chemins::poids;
use crate::erreurs::{change_ailleurs, disque, refus, trop_recent};
use crate::fiches::{self, Rangee};
use crate::fusion::fusionner;
use crate::horloge::maintenant;
use crate::montages::resumer;
use regie_formats::{Auteur, Automation, CodeErreur, Element, Erreur, Fiche, FicheAtelier, Id, Idee, Question, VERSION_ATELIER};

/// Ce que ce changement laisse dans l'historique.
pub(super) enum Inscription {
    Aucune,
    /// Ce que l'action défait se complète ici. Elle fait oublier les annulées du même endroit.
    Nouvelle(Entree),
    /// La dernière action continue : son état d'avant reste, celui d'après se met à jour.
    Suite(Entree),
    /// Annulée ou rétablie : elle se réécrit à sa place, avec son inverse.
    Bascule { lieu: Lieu, entree: Entree, dehors: Vec<Dehors> },
}

#[derive(Default)]
struct Lot {
    ecritures: Vec<Ecriture>,
    defaire: Vec<Defaire>,
    /// Voir `Entree::retire`.
    retire: bool,
}

/// Les fiches d'une même sorte, une fois ce lot écrit.
struct Suite<T> {
    octets: u64,
    nombre: usize,
    changees: Vec<(Id, Option<T>)>,
}

impl<T: Rangee> Suite<T> {
    fn de(atelier: &mut Atelier) -> Self {
        let rangees = T::rangees(atelier);
        Self { octets: rangees.octets, nombre: rangees.par_id.len(), changees: Vec::new() }
    }

    fn poser(&mut self, atelier: &mut Atelier, lot: &mut Lot, id: Id, voulue: Option<Box<T>>) -> Result<(), Erreur> {
        let sur_disque = fiches::lire::<T>(&atelier.racine, &id)?;
        if sur_disque.as_ref().is_some_and(|f| f.version() > T::VERSION) {
            return Err(trop_recent());
        }
        let rangees = T::rangees(atelier);
        let base = rangees.par_id.get(&id);
        let connue = base.is_some();
        let apres = match &voulue {
            Some(voulue) => Some(fiches::reposer(base, voulue, sur_disque.as_ref()).inspect_err(|_| rangees.rafraichir(&id, sur_disque.clone()))?),
            // On ne retire pas une fiche qu'on n'a pas vue dans son état actuel.
            None if base != sur_disque.as_ref() => {
                rangees.rafraichir(&id, sur_disque);
                return Err(change_ailleurs());
            }
            None => None,
        };
        let traces = (sur_disque.as_ref().map(fiches::trace).transpose()?, apres.as_ref().map(fiches::trace).transpose()?);
        let (fichier, texte) = (fiches::chemin_de::<T>(&id), apres.as_ref().map(json).transpose()?);
        self.octets += texte.as_ref().map_or(0, |t| t.len() as u64);
        self.octets = self.octets.saturating_sub(poids(&atelier.racine, &fichier).unwrap_or(0));
        self.nombre = (self.nombre + usize::from(apres.is_some())).saturating_sub(usize::from(connue));
        lot.ecritures.push(Ecriture::new(&atelier.racine, fichier, texte)?);
        // Rien que l'utilisateur ait décidé n'a changé : rien à défaire.
        if traces.0 != traces.1 {
            lot.retire |= perd(&sur_disque, &apres)?;
            lot.defaire.push(T::defaire(id.clone(), sur_disque.map(Box::new), traces.1));
        }
        self.changees.push((id, apres));
        Ok(())
    }

    fn verifier(&self, atelier: &mut Atelier) -> Result<(), Erreur> {
        if self.octets > T::OCTETS_EN_TOUT {
            return Err(refus(CodeErreur::Plein, T::trop_lourdes()));
        }
        // Seulement si l'action en ajoute : un atelier déjà trop plein doit pouvoir se vider.
        if self.nombre > T::NOMBRE && self.nombre > T::rangees(atelier).par_id.len() {
            return Err(refus(CodeErreur::Plein, &T::trop_nombreuses()));
        }
        Ok(())
    }

    fn retenir(self, atelier: &mut Atelier) {
        let rangees = T::rangees(atelier);
        rangees.octets = self.octets;
        for (id, valeur) in self.changees {
            rangees.rafraichir(&id, valeur);
        }
    }
}

/// Rend l'identifiant de l'action inscrite.
pub(super) fn appliquer(atelier: &mut Atelier, changements: Vec<Changement>, inscription: Inscription) -> Result<Option<Id>, Erreur> {
    if atelier.fiche.version > VERSION_ATELIER {
        return Err(trop_recent());
    }
    let mut lot = Lot::default();
    let (mut videos, mut elements) = (Suite::<Fiche>::de(atelier), Suite::<Element>::de(atelier));
    let (mut idees, mut questions) = (Suite::<Idee>::de(atelier), Suite::<Question>::de(atelier));
    let mut automations = Suite::<Automation>::de(atelier);
    let (mut atelier_apres, mut montees) = (None, Vec::new());
    for changement in changements {
        match changement {
            Changement::Fiche(id, voulue) => videos.poser(atelier, &mut lot, id, voulue)?,
            Changement::Element(id, voulu) => elements.poser(atelier, &mut lot, id, voulu)?,
            Changement::Idee(id, voulue) => idees.poser(atelier, &mut lot, id, voulue)?,
            Changement::Question(id, voulue) => questions.poser(atelier, &mut lot, id, voulue)?,
            Changement::Automation(id, voulue) => automations.poser(atelier, &mut lot, id, voulue)?,
            Changement::Atelier(voulu) => {
                let sur_disque = lire_fiche_atelier(&atelier.racine)?;
                if sur_disque.version > VERSION_ATELIER {
                    return Err(trop_recent());
                }
                let apres = reposer_atelier(&atelier.fiche, &voulu, &sur_disque).inspect_err(|_| atelier.fiche = sur_disque.clone())?;
                lot.ecritures.push(Ecriture::new(&atelier.racine, PRINCIPAL.into(), Some(atelier::en_texte(&apres)?))?);
                lot.retire |= perd(&sur_disque, &apres)?;
                lot.defaire.push(Defaire::Atelier { apres: trace_atelier(&apres)?, avant: Box::new(sur_disque) });
                atelier_apres = Some(apres);
            }
            Changement::Paroles(video, geste) => {
                let (ecriture, defaire) = paroles::poser(&atelier.racine, video, geste)?;
                lot.ecritures.push(ecriture);
                lot.defaire.push(defaire);
            }
            Changement::Montage(video, voulu) => {
                let (ecriture, defaire) = montages::poser(&atelier.racine, video.clone(), voulu.clone())?;
                if let Defaire::Montage { avant, .. } = &defaire {
                    lot.retire |= perd(avant, &voulu)?;
                }
                lot.ecritures.push(ecriture);
                lot.defaire.push(defaire);
                montees.push(video);
            }
        }
    }
    videos.verifier(atelier)?;
    elements.verifier(atelier)?;
    idees.verifier(atelier)?;
    questions.verifier(atelier)?;
    automations.verifier(atelier)?;
    let inscrite = inscrire_au_lot(atelier, &mut lot, inscription)?;
    let (action, dehors) = inscrite.map_or((None, Vec::new()), |(id, dehors)| (Some(id), dehors));
    executer(atelier, Intention::new(lot.ecritures, dehors))?;
    if let Some(fiche) = atelier_apres {
        atelier.fiche = fiche;
    }
    videos.retenir(atelier);
    elements.retenir(atelier);
    idees.retenir(atelier);
    questions.retenir(atelier);
    automations.retenir(atelier);
    for video in montees {
        match resumer(&atelier.racine, &video) {
            Some(resume) => atelier.montages.insert(video, resume),
            None => atelier.montages.remove(&video),
        };
    }
    Ok(action)
}

/// L'historique s'écrit comme le reste, et l'action en dernier.
fn inscrire_au_lot(atelier: &Atelier, lot: &mut Lot, inscription: Inscription) -> Result<Option<(Id, Vec<Dehors>)>, Erreur> {
    let mut completer = |entree: &mut Entree| {
        lot.defaire.append(&mut entree.defaire);
        entree.defaire = std::mem::take(&mut lot.defaire);
    };
    let (lieu, entree, dehors) = match inscription {
        Inscription::Aucune => return Ok(None),
        Inscription::Nouvelle(mut entree) => {
            completer(&mut entree);
            if entree.defaire.is_empty() {
                return Ok(None);
            }
            entree.retire = (lot.retire || entree.defaire.iter().any(retire)) && entree.par == Auteur::Ia;
            let lieu = Lieu::de(&entree);
            // Une IA n'emporte pas ce que l'utilisateur vient d'annuler : il doit pouvoir le rétablir.
            if entree.par == Auteur::Utilisateur {
                for oubliee in annulees(&atelier.racine, lieu.video.as_ref())? {
                    lot.ecritures.push(Ecriture::d_historique(&oubliee, None));
                }
            }
            (lieu, entree, Vec::new())
        }
        Inscription::Suite(mut entree) => {
            let ([Defaire::Fiche { avant: Some(avant), apres, .. }], [Defaire::Fiche { apres: neuf, .. }]) = (&mut entree.defaire[..], &lot.defaire[..]) else {
                return Err(change_ailleurs());
            };
            neuf.clone_into(apres);
            let revenue = Some(fiches::trace(&**avant)?) == *apres;
            entree.le = maintenant();
            entree.retire |= lot.retire && entree.par == Auteur::Ia;
            let lieu = Lieu::de(&entree);
            lot.ecritures.push(Ecriture::d_historique(&lieu, if revenue { None } else { Some(json(&entree)?) }));
            return Ok((!revenue).then_some((entree.id, Vec::new())));
        }
        Inscription::Bascule { lieu, mut entree, dehors } => {
            completer(&mut entree);
            (lieu, entree, dehors)
        }
    };
    lot.ecritures.push(Ecriture::d_historique(&lieu, Some(json(&entree)?)));
    Ok(Some((entree.id, dehors)))
}

fn reposer_atelier(base: &FicheAtelier, voulue: &FicheAtelier, sur_disque: &FicheAtelier) -> Result<FicheAtelier, Erreur> {
    let en_valeur = |f: &FicheAtelier| serde_json::to_value(FicheAtelier { revision: 0, ..f.clone() }).map_err(|e| disque(e.into()));
    let fusion = fusionner(&en_valeur(base)?, &en_valeur(voulue)?, &en_valeur(sur_disque)?).ok_or_else(change_ailleurs)?;
    let rendue: FicheAtelier = serde_json::from_value(fusion).map_err(|_| change_ailleurs())?;
    Ok(FicheAtelier { version: rendue.version_voulue(), revision: sur_disque.revision.saturating_add(1), ..rendue })
}
