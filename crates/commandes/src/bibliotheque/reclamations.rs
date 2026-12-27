//! Les plaintes reçues d'un réseau à cause d'un élément.
use regie_langues::dit;
use super::changer;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::horloge::{maintenant, nouvel_id};
use regie_formats::bornes::RECLAMATIONS_MAX;
use regie_formats::{CodeErreur, Element, Erreur, Fait, Id, Reclamation, Reseau};

pub(crate) fn ajouter(atelier: &mut Atelier, element: &Id, texte: String, video: Option<Id>, reseau: Option<Reseau>) -> Result<Fait, Erreur> {
    if let Some(video) = &video {
        atelier.video(video)?;
    }
    changer(atelier, element, dit!("Réclamation notée"), |element| {
        if element.reclamations.len() >= RECLAMATIONS_MAX {
            return Err(refus(CodeErreur::Plein, &dit!("Cet élément a déjà {RECLAMATIONS_MAX} réclamations. Supprime celles qui sont réglées.")));
        }
        element.reclamations.push(Reclamation { id: nouvel_id(), texte, video, reseau, reglee: false, cree_le: maintenant() });
        Ok(())
    })
}

fn rang(element: &Element, reclamation: &Id) -> Result<usize, Erreur> {
    element.reclamations.iter().position(|r| r.id == *reclamation).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cette réclamation n'est plus là.")))
}

pub(crate) fn regler(atelier: &mut Atelier, element: &Id, reclamation: &Id, reglee: bool) -> Result<Fait, Erreur> {
    changer(atelier, element, if reglee { dit!("Réclamation réglée") } else { dit!("Réclamation rouverte") }, |element| {
        let rang = rang(element, reclamation)?;
        element.reclamations[rang].reglee = reglee;
        Ok(())
    })
}

pub(crate) fn retirer(atelier: &mut Atelier, element: &Id, reclamation: &Id) -> Result<Fait, Erreur> {
    changer(atelier, element, dit!("Réclamation retirée"), |element| {
        let rang = rang(element, reclamation)?;
        element.reclamations.remove(rang);
        Ok(())
    })
}
