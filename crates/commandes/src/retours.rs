//! Les retours posés sur une vidéo.
use crate::atelier::Atelier;
use crate::auteur::auteur;
use crate::erreurs::refus;
use crate::horloge::{maintenant, nouvel_id};
use crate::videos::changer;
use regie_formats::bornes::RETOURS_MAX;
use regie_formats::{Auteur, CodeErreur, Erreur, EtatRetour, Fait, Fiche, Id, Point, Retour};

fn rang(fiche: &Fiche, retour: &Id) -> Result<usize, Erreur> {
    fiche.retours.iter().position(|r| r.id == *retour).ok_or_else(|| refus(CodeErreur::Introuvable, "Ce retour n'est plus là."))
}

pub(crate) fn ajouter(atelier: &mut Atelier, video: &Id, instant_s: f64, texte: String, point: Option<Point>) -> Result<Fait, Erreur> {
    changer(atelier, video, "Retour ajouté", |fiche| {
        if fiche.retours.len() >= RETOURS_MAX {
            return Err(refus(CodeErreur::Plein, "Cette vidéo a déjà 500 retours. Supprime ceux qui sont clos."));
        }
        fiche.retours.push(Retour { id: nouvel_id(), instant_s, texte, point, etat: EtatRetour::Ouvert, reponse: None, reponse_par: auteur(), par: auteur(), cree_le: maintenant() });
        Ok(())
    })
}

pub(crate) fn modifier(atelier: &mut Atelier, video: &Id, retour: &Id, texte: Option<String>, etat: Option<EtatRetour>, reponse: Option<String>) -> Result<Fait, Erreur> {
    changer(atelier, video, "Retour modifié", |fiche| {
        let rang = rang(fiche, retour)?;
        let cible = &mut fiche.retours[rang];
        cible.texte = texte.unwrap_or_else(|| std::mem::take(&mut cible.texte));
        // Ce que l'utilisateur a clos, une IA ne le rouvre pas.
        if auteur() != Auteur::Ia || cible.etat != EtatRetour::Clos {
            cible.etat = etat.unwrap_or(cible.etat);
        }
        if reponse.is_some() {
            (cible.reponse, cible.reponse_par) = (reponse, auteur());
        }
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
