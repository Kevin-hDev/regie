//! Où les vidéos sortent : les comptes de l'atelier, et celui de chaque vidéo.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::historique::Changement;
use crate::videos::fait;
use regie_formats::{CodeErreur, Compte, Erreur, Fait, Fiche, FicheAtelier, Id, Reseau};
use std::collections::BTreeSet;

/// Une vidéo garde l'identifiant d'un compte retiré : il ne désigne plus personne, et le même compte rendu la retrouve.
pub(crate) fn changer(atelier: &mut Atelier, comptes: Vec<Compte>) -> Result<Fait, Erreur> {
    if atelier.fiche.comptes == comptes {
        return Ok(Fait { action: None });
    }
    let voulu = FicheAtelier { comptes, ..atelier.fiche.clone() };
    fait(atelier, dit!("Comptes modifiés").into(), None, vec![Changement::Atelier(Box::new(voulu))])
}

pub(crate) fn destiner(atelier: &mut Atelier, videos: Vec<Id>, compte: Option<Id>, sans: BTreeSet<Reseau>) -> Result<Fait, Erreur> {
    if compte.as_ref().is_some_and(|id| atelier.fiche.comptes.iter().all(|c| c.id != *id)) {
        return Err(refus(CodeErreur::Introuvable, dit!("Ce compte n'est plus là. Choisis-en un autre.")));
    }
    let mut changements = Vec::new();
    for id in videos.into_iter().collect::<BTreeSet<_>>() {
        let fiche = atelier.video(&id)?;
        if fiche.controle.compte != compte || fiche.controle.sans != sans {
            let mut voulue: Fiche = fiche.clone();
            (voulue.controle.compte, voulue.controle.sans) = (compte.clone(), sans.clone());
            changements.push(Changement::Fiche(id, Some(Box::new(voulue))));
        }
    }
    let (quoi, seule) = match changements.as_slice() {
        [Changement::Fiche(id, _)] => (dit!("Destination changée").into(), Some(id.clone())),
        plusieurs => (dit!("Destination changée pour {} vidéos", plusieurs.len()), None),
    };
    fait(atelier, quoi, seule, changements)
}
