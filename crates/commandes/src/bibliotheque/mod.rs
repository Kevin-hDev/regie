//! `bibliotheque/<id>.json` : la fiche d'un son ou d'une image. Elle s'écrit par `historique`, comme celle d'une vidéo.
use crate::atelier::Atelier;
use crate::fiches::{self, Rangee, Rangees};
use crate::historique::Defaire;
use regie_formats::bornes::{ELEMENTS_MAX, ELEMENTS_OCTETS, ELEMENT_OCTETS};
use regie_formats::{Element, Erreur, Id, VERSION_ELEMENT};
use std::path::Path;

pub(crate) fn chemin(id: &Id) -> String {
    fiches::chemin_de::<Element>(id)
}

/// Absent : `None`.
#[cfg_attr(not(test), expect(dead_code, reason = "servira aux actions de la bibliothèque"))]
pub(crate) fn lire(atelier: &Path, id: &Id) -> Result<Option<Element>, Erreur> {
    fiches::lire(atelier, id)
}

impl Rangee for Element {
    const DOSSIER: &'static str = "bibliotheque";
    const VERSION: u32 = VERSION_ELEMENT;
    const OCTETS: u64 = ELEMENT_OCTETS;
    const OCTETS_EN_TOUT: u64 = ELEMENTS_OCTETS;
    const NOMBRE: usize = ELEMENTS_MAX;
    const ILLISIBLE: &'static str = "La fiche de cet élément de la bibliothèque est illisible. Récupère une copie de sauvegarde du dossier de Régie.";
    const TROP_LOURDES: &'static str = "La bibliothèque contient trop de texte en tout. Supprime des réclamations déjà réglées, puis recommence.";

    fn trop_nombreuses() -> String {
        format!("La bibliothèque contient {ELEMENTS_MAX} éléments au plus, et il y en aurait davantage. Retires-en, puis recommence.")
    }

    fn id(&self) -> &Id {
        &self.id
    }

    fn version(&self) -> u32 {
        self.version
    }

    fn ecriture(&mut self) -> (&mut u32, &mut String) {
        (&mut self.revision, &mut self.modifie_le)
    }

    fn verifier(&self) -> Result<(), Erreur> {
        self.verifier()
    }

    fn defaire(id: Id, avant: Option<Box<Self>>, apres: Option<String>) -> Defaire {
        Defaire::Element { id, avant, apres }
    }

    fn rangees(atelier: &mut Atelier) -> &mut Rangees<Self> {
        &mut atelier.elements
    }
}
