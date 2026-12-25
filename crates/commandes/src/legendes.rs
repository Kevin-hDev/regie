//! La légende propre à un réseau. Sans elle, il reprend la légende commune, le texte `legende` de la vidéo.
use crate::atelier::Atelier;
use crate::erreurs::ranger_plus_tard;
use crate::fiches;
use crate::historique::{self, Changement, Defaire, Entree};
use crate::horloge::{maintenant, millis, millis_de};
use crate::textes::REGROUPEES_MS;
use regie_formats::{Erreur, Fait, Fiche, Id, Reseau};

fn nom(reseau: Reseau) -> &'static str {
    match reseau {
        Reseau::Tiktok => "TikTok",
        Reseau::Instagram => "Instagram",
        Reseau::Youtube => "YouTube",
        Reseau::Facebook => "Facebook",
        Reseau::Linkedin => "LinkedIn",
        Reseau::X => "X",
        Reseau::Autre => "pour un autre réseau",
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
    let quoi = format!("Légende {} changée", nom(reseau));
    let action = match en_cours(atelier, video, &quoi)? {
        Some(entree) => continuer(atelier, entree, fiche)?,
        None => historique::inscrire(atelier, Entree::nouvelle(quoi, Some(video.clone()), Vec::new()), vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))])?,
    };
    Ok(Fait { action: Some(action) })
}

/// La dernière action, si c'est cette légende, il y a moins d'une minute, et que rien n'a bougé depuis.
fn en_cours(atelier: &Atelier, video: &Id, quoi: &str) -> Result<Option<Entree>, Erreur> {
    let Some(entree) = historique::derniere(atelier)? else { return Ok(None) };
    if entree.quoi != quoi || millis().saturating_sub(millis_de(&entree.id)) >= REGROUPEES_MS {
        return Ok(None);
    }
    let [Defaire::Fiche { id, apres: Some(apres), .. }] = &entree.defaire[..] else { return Ok(None) };
    let (en_memoire, sur_disque) = (atelier.video(video)?, fiches::lire(&atelier.racine, video)?);
    let intacte = |fiche: &Fiche| fiches::trace(fiche).map(|trace| trace == *apres);
    let suite = id == video && intacte(en_memoire)? && sur_disque.as_ref().map_or(Ok(false), intacte)?;
    Ok(suite.then_some(entree))
}

/// Les frappes d'une même minute n'en font qu'une, sinon elles chasseraient les autres actions de l'historique.
fn continuer(atelier: &mut Atelier, ancienne: Entree, fiche: Fiche) -> Result<Id, Erreur> {
    let mut entree = ancienne.clone();
    entree.le = maintenant();
    for morceau in &mut entree.defaire {
        if let Defaire::Fiche { apres, .. } = morceau {
            *apres = Some(fiches::trace(&fiche)?);
        }
    }
    historique::reecrire(atelier, &entree)?;
    if let Err(panne) = historique::noter_reperes(atelier, vec![Changement::Fiche(fiche.id.clone(), Some(Box::new(fiche)))]) {
        // Rien ne s'est écrit : l'action décrit de nouveau la légende restée là. Notée mais coupée, l'écriture se finira seule.
        if !historique::en_suspens(atelier) {
            ranger_plus_tard(historique::reecrire(atelier, &ancienne));
        }
        return Err(panne);
    }
    Ok(entree.id)
}
