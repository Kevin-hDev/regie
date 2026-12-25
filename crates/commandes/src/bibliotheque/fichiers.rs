//! Où sont les fichiers d'un élément. Sa fiche a pu être écrite par quelqu'un d'autre : rien n'en sort qui mène hors de son
//! dossier, ni vers un fichier que son identifiant ne désigne pas.
use crate::chemins::{morceau, Sorte};
use crate::erreurs::refus;
use crate::fiches::Rangee;
use crate::sources::{dans_le_nuage, Trace};
use regie_formats::{CodeErreur, Element, Erreur, Id, Preuve};
use std::path::{Component, Path, PathBuf};

/// L'identifiant : le début de l'empreinte. Le même fichier donne le même élément sur tous les ordinateurs.
const MARQUE: usize = 40;

pub(crate) fn identifiant(empreinte: &str) -> Result<Id, Erreur> {
    let marque = empreinte.get(..MARQUE).unwrap_or(empreinte);
    Id::try_from(marque.to_owned()).map_err(|_| forgee())
}

fn forgee() -> Erreur {
    refus(CodeErreur::HorsLimites, "La fiche de cet élément ne désigne pas un fichier de la bibliothèque. Récupère une copie de sauvegarde du dossier de Régie, ou ajoute à nouveau l'original.")
}

pub(crate) fn dossier(element: &Id) -> String {
    format!("{}/{element}", Element::DOSSIER)
}

pub(super) fn dossier_des_preuves(element: &Id) -> String {
    format!("{}/preuves", dossier(element))
}

/// `nom` : un nom, et rien d'autre, sur Mac comme sur Windows.
pub(super) fn dans(racine: &Path, dossier: &str, nom: &str) -> Result<PathBuf, Erreur> {
    let seul = !nom.contains(['/', '\\', ':']) && matches!(Path::new(nom).components().next(), Some(Component::Normal(_)));
    if seul { morceau(racine, &format!("{dossier}/{nom}"), Sorte::Fichier) } else { Err(forgee()) }
}

/// Le fichier de l'élément, qu'il soit là ou non.
pub(crate) fn fichier(racine: &Path, element: &Element) -> Result<PathBuf, Erreur> {
    if identifiant(&element.empreinte)? == element.id { dans(racine, &dossier(&element.id), &element.fichier) } else { Err(forgee()) }
}

pub(super) fn preuve(racine: &Path, element: &Id, preuve: &Preuve) -> Result<PathBuf, Erreur> {
    dans(racine, &dossier_des_preuves(element), &preuve.fichier)
}

pub(super) struct Present {
    pub chemin: PathBuf,
    pub trace: Trace,
    /// Un service de synchronisation n'en garde que le nom ici : le lire le téléchargerait.
    pub en_ligne: bool,
}

/// Là, et de la taille notée : une copie coupée ou un partage en cours n'en a que le début.
pub(super) fn present(place: Result<PathBuf, Erreur>, octets: u64) -> Option<Present> {
    let chemin = place.ok()?;
    let infos = chemin.symlink_metadata().ok().filter(|infos| infos.is_file() && infos.len() == octets)?;
    Some(Present { chemin, trace: Trace::new(&infos), en_ligne: dans_le_nuage(&infos) })
}
