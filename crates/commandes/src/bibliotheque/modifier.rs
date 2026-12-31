//! Changer un champ d'un élément.
use regie_langues::dit;
use super::{changer, connu};
use crate::atelier::Atelier;
use crate::erreurs::refus;
use regie_formats::{ChampElement, CodeErreur, Erreur, Fait, Id, Rayon};

pub(crate) fn modifier(atelier: &mut Atelier, id: &Id, champ: ChampElement) -> Result<Fait, Erreur> {
    let nom = match connu(atelier, id)?.rayon {
        Rayon::Musique => dit!("Musique"),
        Rayon::Bruitage => dit!("Bruitage"),
        Rayon::Voix => dit!("Voix"),
        Rayon::Image => dit!("Image"),
    };
    let change = match &champ {
        ChampElement::Titre { .. } => dit!("titre changé"),
        ChampElement::Auteur { .. } => dit!("auteur changé"),
        ChampElement::Lien { .. } => dit!("lien changé"),
        ChampElement::Credit { .. } => dit!("crédit changé"),
        ChampElement::Rayon { .. } => dit!("rubrique changée"),
        ChampElement::Etiquettes { .. } => dit!("étiquettes changées"),
        ChampElement::Licence { .. } => dit!("licence changée"),
        ChampElement::ContentId { .. } => dit!("Content ID changé"),
    };
    changer(atelier, id, dit!("{nom} : {change}"), |element| {
        match champ {
            ChampElement::Titre { texte } => element.titre = texte,
            ChampElement::Auteur { texte } => element.auteur = texte,
            ChampElement::Lien { texte } => element.lien = texte,
            ChampElement::Credit { texte } => element.credit = texte,
            ChampElement::Rayon { rayon } if (rayon == Rayon::Image) != (element.rayon == Rayon::Image) => {
                return Err(refus(CodeErreur::DemandeInvalide, dit!("Un son ne se range pas avec les images, ni une image avec les sons.")));
            }
            ChampElement::Rayon { rayon } => (element.rayon, element.version) = (rayon, rayon.version()),
            ChampElement::Etiquettes { etiquettes } => element.etiquettes = etiquettes,
            ChampElement::Licence { licence } => element.licence = licence,
            ChampElement::ContentId { content_id } => element.content_id = content_id,
        }
        Ok(())
    })
}
