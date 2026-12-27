//! La légende propre à un réseau. Sans elle, il reprend la légende commune, le texte `legende` de la vidéo.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::auteur::auteur;
use crate::fiches;
use crate::historique::{self, Changement, Defaire, Entree};
use crate::horloge::{millis, millis_de};
use crate::textes::REGROUPEES_MS;
use regie_formats::{Auteur, Erreur, Fait, Fiche, Id, Reseau};

pub(crate) fn nom(reseau: Reseau) -> &'static str {
    match reseau {
        Reseau::Tiktok => "TikTok",
        Reseau::Instagram => "Instagram",
        Reseau::Youtube => "YouTube",
        Reseau::Facebook => "Facebook",
        Reseau::Linkedin => "LinkedIn",
        Reseau::X => "X",
        Reseau::Autre => dit!("pour un autre réseau"),
    }
}

pub(crate) fn ecrire(atelier: &mut Atelier, video: &Id, reseau: Reseau, texte: String) -> Result<Fait, Erreur> {
    let avant = atelier.video(video)?;
    let mut fiche = avant.clone();
    if texte.trim().is_empty() {
        fiche.legendes.remove(&reseau);
    } else {
        fiche.legendes.insert(reseau, texte);
    }
    if fiche == *avant {
        return Ok(Fait { action: None });
    }
    let quoi = dit!("Légende {} changée", nom(reseau));
    let voulues = fiche.legendes.clone();
    let changements = vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))];
    // Ce que fait une IA se dit et s'annule toujours : revenue au départ, son écriture est une action de plus.
    let revient = |entree: &Entree| matches!(&entree.defaire[..], [Defaire::Fiche { avant: Some(depart), .. }] if depart.legendes == voulues);
    // Les frappes d'une même minute n'en font qu'une, sinon elles chasseraient les autres actions de l'historique.
    let action = match en_cours(atelier, video, &quoi)?.filter(|e| e.par == Auteur::Utilisateur || !revient(e)) {
        Some(entree) => historique::prolonger(atelier, entree, changements)?,
        None => historique::inscrire(atelier, Entree::nouvelle(quoi, Some(video.clone()), Vec::new()), changements)?,
    };
    Ok(Fait { action })
}

/// La dernière action, si c'est cette légende, de la même main, il y a moins d'une minute, et que rien n'a bougé depuis.
fn en_cours(atelier: &Atelier, video: &Id, quoi: &str) -> Result<Option<Entree>, Erreur> {
    let Some(entree) = historique::derniere(atelier)? else { return Ok(None) };
    if entree.quoi != quoi || entree.par != auteur() || millis().saturating_sub(millis_de(&entree.id)) >= REGROUPEES_MS {
        return Ok(None);
    }
    let [Defaire::Fiche { id, apres: Some(apres), .. }] = &entree.defaire[..] else { return Ok(None) };
    let (en_memoire, sur_disque) = (atelier.video(video)?, fiches::lire(&atelier.racine, video)?);
    let intacte = |fiche: &Fiche| fiches::trace(fiche).map(|trace| trace == *apres);
    let suite = id == video && intacte(en_memoire)? && sur_disque.as_ref().map_or(Ok(false), intacte)?;
    Ok(suite.then_some(entree))
}
