//! `bibliotheque/<id>.json` : la fiche d'un son ou d'une image. Elle s'écrit par `historique`, comme celle d'une vidéo.
mod ajouter;
mod alertes;
mod apport;
mod chantier;
mod credit;
mod dossier;
mod examiner;
mod exporter;
mod fichiers;
mod modifier;
mod montrer;
mod preuves;
mod recevoir;
mod reclamations;
mod retirer;
mod trouves;
mod usages;
mod voir;
mod zip;

pub(crate) use ajouter::ajouter;
pub(crate) use alertes::{alertes, aujourd_hui};
pub(crate) use apport::{lisible, Apport};
pub(crate) use credit::credit;
pub(crate) use exporter::exporter;
pub(crate) use fichiers::{fichier, identifiant, present, sortir};
pub(crate) use modifier::modifier;
pub(crate) use montrer::montrable;
pub(crate) use preuves::{ajouter as ajouter_preuves, retirer as retirer_preuve};
pub(crate) use reclamations::{ajouter as ajouter_reclamation, regler as regler_reclamation, retirer as retirer_reclamation};
pub(crate) use retirer::retirer;
pub(crate) use trouves::{lister as lister_trouves, prendre};
pub(crate) use voir::{detail, lister, Morceaux};

use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::fiches::{self, Rangee, Rangees};
use crate::historique::{inscrire, Changement, Defaire, Entree};
use regie_formats::bornes::{ELEMENTS_MAX, ELEMENTS_OCTETS, ELEMENT_OCTETS};
use regie_formats::{CodeErreur, Element, Erreur, Fait, Id, Rayon, VERSION_ELEMENT};

pub(crate) fn chemin(id: &Id) -> String {
    fiches::chemin_de::<Element>(id)
}

/// Absent : `None`.
#[cfg(test)]
pub(crate) fn lire(atelier: &std::path::Path, id: &Id) -> Result<Option<Element>, Erreur> {
    fiches::lire(atelier, id)
}

/// Comme il est dans la mémoire, donc sur le disque.
fn connu<'a>(atelier: &'a Atelier, id: &Id) -> Result<&'a Element, Erreur> {
    atelier.elements.par_id.get(id).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cet élément n'est plus dans la bibliothèque. Reviens à la liste.")))
}

/// Une action annulable sur un élément ; rien ne s'écrit si `changement` n'a rien changé.
fn changer(atelier: &mut Atelier, id: &Id, quoi: impl Into<String>, changement: impl FnOnce(&mut Element) -> Result<(), Erreur>) -> Result<Fait, Erreur> {
    let avant = connu(atelier, id)?;
    let mut element = avant.clone();
    changement(&mut element)?;
    if element == *avant {
        return Ok(Fait { action: None });
    }
    let action = inscrire(atelier, Entree::nouvelle(quoi, None, Vec::new()), vec![Changement::Element(id.clone(), Some(Box::new(element)))])?;
    Ok(Fait { action })
}

/// Le nom d'une action dans l'historique. `None` : de plusieurs rayons.
pub(crate) fn ajoutes(rayon: Option<Rayon>, nombre: usize) -> String {
    match (rayon, nombre) {
        (Some(Rayon::Musique), 1) => dit!("Musique ajoutée").into(),
        (Some(Rayon::Musique), _) => dit!("{nombre} musiques ajoutées"),
        (Some(Rayon::Bruitage), 1) => dit!("Bruitage ajouté").into(),
        (Some(Rayon::Bruitage), _) => dit!("{nombre} bruitages ajoutés"),
        (Some(Rayon::Voix), 1) => dit!("Voix ajoutée").into(),
        (Some(Rayon::Voix), _) => dit!("{nombre} voix ajoutées"),
        (Some(Rayon::Image), 1) => dit!("Image ajoutée").into(),
        (Some(Rayon::Image), _) => dit!("{nombre} images ajoutées"),
        (None, 1) => dit!("Élément ajouté").into(),
        (None, _) => dit!("{nombre} éléments ajoutés"),
    }
}

fn retires(rayon: Option<Rayon>, nombre: usize) -> String {
    match (rayon, nombre) {
        (Some(Rayon::Musique), 1) => dit!("Musique retirée").into(),
        (Some(Rayon::Musique), _) => dit!("{nombre} musiques retirées"),
        (Some(Rayon::Bruitage), 1) => dit!("Bruitage retiré").into(),
        (Some(Rayon::Bruitage), _) => dit!("{nombre} bruitages retirés"),
        (Some(Rayon::Voix), 1) => dit!("Voix retirée").into(),
        (Some(Rayon::Voix), _) => dit!("{nombre} voix retirées"),
        (Some(Rayon::Image), 1) => dit!("Image retirée").into(),
        (Some(Rayon::Image), _) => dit!("{nombre} images retirées"),
        (None, 1) => dit!("Élément retiré").into(),
        (None, _) => dit!("{nombre} éléments retirés"),
    }
}

impl Rangee for Element {
    const DOSSIER: &'static str = "bibliotheque";
    const VERSION: u32 = VERSION_ELEMENT;
    const OCTETS: u64 = ELEMENT_OCTETS;
    const OCTETS_EN_TOUT: u64 = ELEMENTS_OCTETS;
    const NOMBRE: usize = ELEMENTS_MAX;
    fn illisible() -> &'static str {
        dit!("La fiche de cet élément de la bibliothèque est illisible. Récupère une copie de sauvegarde du dossier de Régie.")
    }
    fn trop_lourdes() -> &'static str {
        dit!("La bibliothèque contient trop de texte en tout. Retire des réclamations déjà réglées, puis recommence.")
    }

    fn trop_nombreuses() -> String {
        dit!("La bibliothèque contient {ELEMENTS_MAX} éléments au plus, et il y en aurait davantage. Retires-en, puis recommence.")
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
