//! Les erreurs à ne plus refaire : la liste, et les vidéos où elles sont revenues.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::historique::Changement;
use crate::horloge::{maintenant, nouvel_id};
use crate::videos::fait;
use regie_formats::bornes::LECONS_MAX;
use regie_formats::{CodeErreur, Consigne, Erreur, Fait, Fiche, FicheAtelier, Id, Lecon, LeconVue};
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Celles qui reviennent le plus d'abord ; celles au repos à la fin.
pub(crate) fn lister(atelier: &Atelier) -> Vec<LeconVue> {
    let mut vues: BTreeMap<&Id, Vec<&Fiche>> = BTreeMap::new();
    atelier.fiches.par_id.values().flat_map(|f| f.lecons_vues.iter().map(move |lecon| (lecon, f))).for_each(|(lecon, f)| vues.entry(lecon).or_default().push(f));
    let voir = |lecon: &Lecon| {
        let modele = lecon.consigne.exemple.as_ref().map(|e| &e.video);
        // L'erreur vient de la vidéo d'exemple : elle n'y est pas revenue.
        let mut revenue: Vec<&Fiche> = vues.remove(&lecon.id).unwrap_or_default().into_iter().filter(|f| Some(&f.id) != modele).collect();
        revenue.sort_by(|a, b| b.creee_le.cmp(&a.creee_le));
        LeconVue {
            lecon: lecon.clone(),
            exemple: modele.and_then(|id| atelier.fiches.par_id.get(id)).map(|f| f.titre.clone()),
            revenue_dans: revenue.into_iter().map(|f| f.id.clone()).collect(),
        }
    };
    let mut lecons: Vec<LeconVue> = atelier.fiche.lecons.iter().map(voir).collect();
    lecons.sort_by_key(|l| (l.lecon.consigne.au_repos, Reverse(l.revenue_dans.len())));
    lecons
}

fn introuvable() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Cette erreur à ne plus refaire n'est plus dans la liste."))
}

pub(crate) fn ecrire(atelier: &mut Atelier, lecon: Option<Id>, consigne: Consigne) -> Result<Fait, Erreur> {
    let mut lecons = atelier.fiche.lecons.clone();
    let ancienne = lecon.map(|id| lecons.iter().position(|l| l.id == id).ok_or_else(introuvable)).transpose()?;
    let avant = ancienne.map(|rang| &lecons[rang].consigne);
    if avant == Some(&consigne) {
        return Ok(Fait { action: None });
    }
    // Ce qu'elle désignait déjà a pu être retiré depuis : cela n'empêche pas de changer le reste.
    if consigne.compte.as_ref().is_some_and(|id| avant.and_then(|a| a.compte.as_ref()) != Some(id) && atelier.fiche.comptes.iter().all(|c| c.id != *id)) {
        return Err(refus(CodeErreur::Introuvable, dit!("Ce compte n'est plus là. Choisis-en un autre.")));
    }
    if consigne.exemple.as_ref().is_some_and(|e| avant.and_then(|a| a.exemple.as_ref()).map(|a| &a.video) != Some(&e.video) && !atelier.fiches.par_id.contains_key(&e.video)) {
        return Err(refus(CodeErreur::Introuvable, dit!("La vidéo d'exemple n'est plus dans Régie. Choisis-en une autre.")));
    }
    let quoi = match ancienne {
        Some(rang) => {
            lecons[rang].consigne = consigne;
            dit!("Erreur à ne plus refaire modifiée")
        }
        None if lecons.len() >= LECONS_MAX => return Err(refus(CodeErreur::Plein, &dit!("La liste a déjà {LECONS_MAX} erreurs à ne plus refaire. Retire celles qui ne servent plus."))),
        None => {
            lecons.push(Lecon { id: nouvel_id(), consigne, creee_le: maintenant() });
            dit!("Erreur à ne plus refaire ajoutée")
        }
    };
    enregistrer(atelier, quoi, lecons)
}

pub(crate) fn retirer(atelier: &mut Atelier, lecon: &Id) -> Result<Fait, Erreur> {
    let mut lecons = atelier.fiche.lecons.clone();
    lecons.retain(|l| l.id != *lecon);
    if lecons.len() == atelier.fiche.lecons.len() {
        return Err(introuvable());
    }
    enregistrer(atelier, dit!("Erreur à ne plus refaire retirée"), lecons)
}

fn enregistrer(atelier: &mut Atelier, quoi: &str, lecons: Vec<Lecon>) -> Result<Fait, Erreur> {
    let voulu = FicheAtelier { lecons, ..atelier.fiche.clone() };
    fait(atelier, quoi.into(), None, vec![Changement::Atelier(Box::new(voulu))])
}

/// Elles y restent une fois corrigées : on compte les fois où elles reviennent.
pub(crate) fn noter_revenues(fiche: &mut Fiche, lecons: &[Lecon], revenues: impl IntoIterator<Item = Id>) {
    fiche.lecons_vues.extend(revenues);
    // Celles qui ont été retirées de la liste ne prennent la place d'aucune autre.
    if fiche.lecons_vues.len() > LECONS_MAX {
        fiche.lecons_vues.retain(|id| lecons.iter().any(|l| l.id == *id));
    }
}
