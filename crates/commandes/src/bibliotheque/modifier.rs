//! Changer un champ d'un élément.
use super::{changer, connu};
use crate::atelier::Atelier;
use crate::erreurs::refus;
use regie_formats::{ChampElement, CodeErreur, Erreur, Fait, Id, Rayon};

pub(crate) fn modifier(atelier: &mut Atelier, id: &Id, champ: ChampElement) -> Result<Fait, Erreur> {
    let nom = match connu(atelier, id)?.rayon {
        Rayon::Musique => "Musique",
        Rayon::Bruitage => "Bruitage",
        Rayon::Image => "Image",
    };
    let change = match &champ {
        ChampElement::Titre { .. } => "titre changé",
        ChampElement::Auteur { .. } => "auteur changé",
        ChampElement::Lien { .. } => "lien changé",
        ChampElement::Credit { .. } => "crédit changé",
        ChampElement::Rayon { .. } => "rubrique changée",
        ChampElement::Etiquettes { .. } => "étiquettes changées",
        ChampElement::Licence { .. } => "licence changée",
        ChampElement::ContentId { .. } => "Content ID changé",
    };
    changer(atelier, id, format!("{nom} : {change}"), |element| {
        match champ {
            ChampElement::Titre { texte } => element.titre = texte,
            ChampElement::Auteur { texte } => element.auteur = texte,
            ChampElement::Lien { texte } => element.lien = texte,
            ChampElement::Credit { texte } => element.credit = texte,
            ChampElement::Rayon { rayon } if (rayon == Rayon::Image) != (element.rayon == Rayon::Image) => {
                return Err(refus(CodeErreur::DemandeInvalide, "Un son ne se range pas avec les images, ni une image avec les sons."));
            }
            ChampElement::Rayon { rayon } => element.rayon = rayon,
            ChampElement::Etiquettes { etiquettes } => element.etiquettes = etiquettes,
            ChampElement::Licence { licence } => element.licence = licence,
            ChampElement::ContentId { content_id } => element.content_id = content_id,
        }
        Ok(())
    })
}
