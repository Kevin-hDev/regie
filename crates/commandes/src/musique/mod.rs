//! Décider de la musique d'une vidéo, et régler ses pistes. Rien ne s'entend tant qu'elle n'est pas posée.
mod nommer;

use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::historique::{inscrire, Changement, Entree};
use regie_formats::{ChoixMusique, CodeErreur, Erreur, Fait, GesteMusique, Id, Musique, Piste, Rayon};
use std::collections::BTreeSet;

fn nom_du_choix(choix: ChoixMusique) -> &'static str {
    match choix {
        ChoixMusique::AChoisir => dit!("Musique à choisir"),
        ChoixMusique::Ici => dit!("Musique posée par Régie"),
        ChoixMusique::DejaDedans => dit!("Musique déjà dans la vidéo"),
        ChoixMusique::DansLeReseau => dit!("Musique ajoutée dans l'application"),
        ChoixMusique::Sans => dit!("Vidéo sans musique"),
    }
}

fn noter(atelier: &mut Atelier, video: &Id, voulue: Musique, quoi: impl FnOnce(&Musique, &Musique) -> String) -> Result<Fait, Erreur> {
    let mut fiche = atelier.video(video)?.clone();
    if fiche.musique == voulue {
        return Ok(Fait { action: None });
    }
    let quoi = quoi(&fiche.musique, &voulue);
    fiche.musique = voulue;
    let action = inscrire(atelier, Entree::nouvelle(quoi, Some(video.clone()), Vec::new()), vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))])?;
    Ok(Fait { action })
}

/// Seulement ce qui vient d'être ajouté : un morceau retiré de la bibliothèque depuis ne doit pas empêcher de régler les autres.
fn connus<'i>(atelier: &Atelier, neufs: impl Iterator<Item = &'i Id>) -> Result<(), Erreur> {
    for id in neufs {
        match atelier.elements.par_id.get(id) {
            None => return Err(refus(CodeErreur::Introuvable, dit!("Ce morceau n'est plus dans la bibliothèque. Ajoute-le de nouveau, puis recommence."))),
            Some(element) if element.rayon == Rayon::Image => return Err(refus(CodeErreur::DemandeInvalide, dit!("Une image ne s'écoute pas. Choisis une musique, un bruitage ou une voix."))),
            Some(_) => {}
        }
    }
    Ok(())
}

/// Un montage porte sa musique : la fiche n'a plus rien à en dire.
pub(crate) fn hors_montage(atelier: &Atelier, video: &Id) -> Result<(), Erreur> {
    if atelier.montages.contains_key(video) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("La musique de cette vidéo se règle dans son montage.")));
    }
    Ok(())
}

pub(crate) fn choisir(atelier: &mut Atelier, video: &Id, choix: ChoixMusique, deja: BTreeSet<Id>) -> Result<Fait, Erreur> {
    let avant = &atelier.video(video)?.musique;
    hors_montage(atelier, video)?;
    if choix == ChoixMusique::Ici && avant.pistes.is_empty() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Aucun morceau n'est encore choisi pour cette vidéo. Ajoutes-en un.")));
    }
    connus(atelier, deja.difference(&avant.deja))?;
    let voulue = Musique { choix, deja, pistes: avant.pistes.clone() };
    noter(atelier, video, voulue, |avant, apres| if avant.choix == apres.choix { dit!("Morceaux déjà dans la vidéo changés") } else { nom_du_choix(apres.choix) }.into())
}

pub(crate) fn changer(atelier: &mut Atelier, video: &Id, pistes: Vec<Piste>, geste: GesteMusique) -> Result<Fait, Erreur> {
    let avant = &atelier.video(video)?.musique;
    hors_montage(atelier, video)?;
    if avant.choix == ChoixMusique::DejaDedans {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Cette vidéo a déjà sa musique : une seconde se mélangerait à elle. Dis d'abord qu'elle n'en a pas.")));
    }
    let morceaux = |pistes: &[Piste]| pistes.iter().flat_map(|p| &p.parties).map(|p| p.morceau.clone()).collect::<BTreeSet<_>>();
    connus(atelier, morceaux(&pistes).difference(&morceaux(&avant.pistes)))?;
    let choix = match (pistes.is_empty(), avant.pistes.is_empty()) {
        (false, _) => ChoixMusique::Ici,
        // Tout est effacé : la question se repose.
        (true, false) => ChoixMusique::AChoisir,
        (true, true) => avant.choix,
    };
    let voulue = Musique { choix, deja: BTreeSet::new(), pistes };
    noter(atelier, video, voulue, |avant, apres| {
        let geste = nommer::nommer(&avant.pistes, &apres.pistes, geste);
        geste.unwrap_or_else(|| if avant.choix == apres.choix { dit!("Pistes rangées autrement") } else { nom_du_choix(apres.choix) }.into())
    })
}
