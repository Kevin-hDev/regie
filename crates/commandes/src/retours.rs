//! Les retours posés sur une vidéo.
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::{maintenant, nouvel_id};
use regie_formats::bornes::RETOURS_MAX;
use regie_formats::{Auteur, CodeErreur, Erreur, EtatRetour, Fait, Fiche, Id, Point, Retour};

fn changer(atelier: &mut Atelier, video: &Id, quoi: &str, changement: impl FnOnce(&mut Fiche) -> Result<(), Erreur>) -> Result<Fait, Erreur> {
    let mut fiche = atelier.video(video)?.clone();
    let avant = fiche.clone();
    changement(&mut fiche)?;
    if fiche == avant {
        return Ok(Fait { action: None });
    }
    let entree = Entree::nouvelle(quoi, Some(video.clone()), Vec::new());
    let action = inscrire(atelier, entree, vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))])?;
    Ok(Fait { action: Some(action) })
}

fn rang(fiche: &Fiche, retour: &Id) -> Result<usize, Erreur> {
    fiche.retours.iter().position(|r| r.id == *retour).ok_or_else(|| refus(CodeErreur::Introuvable, "Ce retour n'est plus là."))
}

pub(crate) fn ajouter(atelier: &mut Atelier, video: &Id, instant_s: f64, texte: String, point: Option<Point>) -> Result<Fait, Erreur> {
    changer(atelier, video, "Retour ajouté", |fiche| {
        if fiche.retours.len() >= RETOURS_MAX {
            return Err(refus(CodeErreur::Plein, "Cette vidéo a déjà 500 retours. Supprime ceux qui sont clos."));
        }
        fiche.retours.push(Retour { id: nouvel_id(), instant_s, texte, point, etat: EtatRetour::Ouvert, reponse: None, par: Auteur::Utilisateur, cree_le: maintenant() });
        Ok(())
    })
}

pub(crate) fn modifier(atelier: &mut Atelier, video: &Id, retour: &Id, texte: Option<String>, etat: Option<EtatRetour>, reponse: Option<String>) -> Result<Fait, Erreur> {
    changer(atelier, video, "Retour modifié", |fiche| {
        let rang = rang(fiche, retour)?;
        let cible = &mut fiche.retours[rang];
        cible.texte = texte.unwrap_or_else(|| std::mem::take(&mut cible.texte));
        cible.etat = etat.unwrap_or(cible.etat);
        cible.reponse = reponse.or_else(|| cible.reponse.take());
        Ok(())
    })
}

pub(crate) fn retirer(atelier: &mut Atelier, video: &Id, retour: &Id) -> Result<Fait, Erreur> {
    changer(atelier, video, "Retour supprimé", |fiche| {
        let rang = rang(fiche, retour)?;
        fiche.retours.remove(rang);
        Ok(())
    })
}
