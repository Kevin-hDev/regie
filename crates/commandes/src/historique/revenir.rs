//! Revenir à un moment d'une vidéo : ses actions basculées une à une, dans l'ordre où elles se sont faites.
use regie_langues::dit;
use super::basculer::{basculer, permise};
use super::dossiers::{annulee, lieux, tete, Lieu};
use super::liste::{entree, lisibles};
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::etat::Sources;
use crate::porte_ia::droits::refuse;
use regie_formats::bornes::ACTION_OCTETS;
use regie_formats::{CodeErreur, DroitIa, Erreur, Id};

/// `action` devient la dernière faite ; `None` : aucune ne l'est plus. S'arrête au premier refus : chaque bascule est entière,
/// donc la vidéo est alors dans l'état d'un des moments traversés.
pub(crate) fn revenir_a(atelier: &mut Atelier, sources: &Sources, video: &Id, action: Option<&Id>, siennes: bool) -> Result<(), Erreur> {
    let lieux = lieux(&atelier.racine, Some(video))?;
    if action.is_some_and(|action| !lieux.iter().any(|lieu| lieu.id == *action)) {
        return Err(refus(CodeErreur::Introuvable, dit!("Ce moment n'est plus dans l'historique de cette vidéo.")));
    }
    let gardee = |lieu: &&Lieu| action.is_some_and(|action| lieu.id <= *action);
    let est_annulee = |lieu: &&Lieu| annulee(&atelier.racine, lieu).is_some();
    let a_annuler = lieux.iter().filter(|lieu| !gardee(lieu) && !est_annulee(lieu));
    let a_retablir = lieux.iter().rev().filter(|lieu| gardee(lieu) && est_annulee(lieu));
    let a_basculer: Vec<Lieu> = a_annuler.chain(a_retablir).cloned().collect();
    // Tout ou rien : arrêtée devant un geste de l'utilisateur, elle laisserait la vidéo à mi-chemin.
    if siennes && !a_basculer.iter().all(|lieu| tete(&atelier.racine, lieu).is_some_and(|e| permise(&e, siennes))) {
        return Err(refuse(DroitIa::Annuler));
    }
    if lisibles(&atelier.racine, a_basculer.iter(), ACTION_OCTETS) < a_basculer.len() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Il y a trop de choses à changer d'un seul coup. Reviens d'abord à un moment plus proche, puis recommence.")));
    }
    for lieu in a_basculer {
        // Illisible : elle ne se montre pas dans la liste, et n'est pas un moment où l'on passe.
        if let Some(entree) = entree(&atelier.racine, &lieu) {
            basculer(atelier, sources, lieu, entree, siennes)?;
        }
    }
    Ok(())
}
