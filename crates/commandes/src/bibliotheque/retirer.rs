//! Retirer des éléments. Leurs fichiers restent : annuler les ramène, et les ajouter à nouveau ne recopie rien.
use super::{connu, phrase, usages};
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::historique::{inscrire, Changement, Entree};
use regie_formats::{CodeErreur, Erreur, Fait, Id};
use std::collections::BTreeSet;

pub(crate) fn retirer(atelier: &mut Atelier, elements: Vec<Id>) -> Result<Fait, Erreur> {
    let rayons = elements.iter().map(|id| connu(atelier, id).map(|e| e.rayon)).collect::<Result<BTreeSet<_>, _>>()?;
    refuser_s_ils_servent(atelier, &elements)?;
    let rayon = rayons.first().copied().filter(|_| rayons.len() == 1);
    let quoi = phrase(rayon, elements.len(), "retiré");
    let action = inscrire(atelier, Entree::nouvelle(quoi, None, Vec::new()), elements.into_iter().map(|id| Changement::Element(id, None)).collect())?;
    Ok(Fait { action })
}

/// En bloc : à moitié retirés, il faudrait chercher lesquels.
fn refuser_s_ils_servent(atelier: &Atelier, elements: &[Id]) -> Result<(), Erreur> {
    let usages = usages::relever(atelier.fiches.par_id.values());
    let servent: Vec<_> = elements.iter().filter_map(|id| usages.get(id)).collect();
    let videos = servent.iter().flat_map(|v| v.iter().map(|video| &video.id)).collect::<BTreeSet<_>>().len();
    let message = match (videos, elements.len()) {
        (0, _) => return Ok(()),
        (1, 1) => "Une vidéo s'en sert encore. Remplace-le dans cette vidéo, puis recommence.".into(),
        (_, 1) => format!("{videos} vidéos s'en servent encore. Remplace-le dans ces vidéos, puis recommence."),
        _ => {
            let de = if servent.len() == 1 { "d'un de ces éléments".into() } else { format!("de {} de ces éléments", servent.len()) };
            let qui = if videos == 1 { "une vidéo se sert encore".into() } else { format!("{videos} vidéos se servent encore") };
            format!("Rien n'a été retiré : {qui} {de}. Enlève-les de ta sélection, puis recommence.")
        }
    };
    Err(refus(CodeErreur::DemandeInvalide, &message))
}
