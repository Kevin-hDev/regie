//! Où sont les fichiers d'un élément : le sien dans « Bibliothèque », que l'utilisateur ouvre ; ses preuves avec les notes de Régie.
//! Sa fiche a pu être écrite par quelqu'un d'autre : rien n'en sort qui mène hors de ces dossiers, ni vers un fichier que son identifiant ne désigne pas.
use regie_langues::dit;
use crate::atelier::{creer, lieu, rayons};
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer_dossier, pas};
use crate::erreurs::{disque, refus};
use crate::fiches::Rangee;
use crate::reconnaitre::compose;
use crate::sources::{dans_le_nuage, Trace};
use regie_formats::{CodeErreur, Element, Erreur, Id, Preuve};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// L'identifiant : le début de l'empreinte. Le même fichier donne le même élément sur tous les ordinateurs.
const MARQUE: usize = 40;

pub(crate) fn identifiant(empreinte: &str) -> Result<Id, Erreur> {
    let marque = empreinte.get(..MARQUE).unwrap_or(empreinte);
    Id::try_from(marque.to_owned()).map_err(|_| forgee())
}

fn forgee() -> Erreur {
    refus(CodeErreur::HorsLimites, dit!("La fiche de cet élément ne désigne pas un fichier de la bibliothèque. Récupère une copie de sauvegarde du dossier de Régie, ou ajoute à nouveau l'original."))
}

pub(super) fn dossier(element: &Id) -> String {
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

/// Le fichier de l'élément, qu'il soit là ou non. Régie ne le déplace pas : une musique passée dans les bruitages est encore dans
/// « Musiques ». Resté dans le dossier de son élément, il y est cherché d'abord : ce dossier n'est qu'à lui, alors qu'un autre de
/// même nom et de même taille peut occuper sa place dans « Musiques ».
pub(crate) fn fichier(racine: &Path, element: &Element) -> Result<PathBuf, Erreur> {
    if identifiant(&element.empreinte)? != element.id {
        return Err(forgee());
    }
    let mut places = rayons(element.rayon).map(|rayon| dans(lieu(racine), &rayon, &element.fichier));
    let attendue = places.next().ok_or_else(forgee)??;
    let est_le_sien = |place: &PathBuf| place.symlink_metadata().is_ok_and(|infos| infos.is_file() && infos.len() == element.octets);
    let avant = dans(racine, &dossier(&element.id), &element.fichier).ok();
    Ok(avant.into_iter().chain([attendue.clone()]).chain(places.flatten()).find(est_le_sien).unwrap_or(attendue))
}

/// Sort un fichier du dossier de son élément, où il était avant « Bibliothèque ». Sa place prise par un autre, il y reste :
/// `fichier` l'y trouve.
pub(crate) fn sortir(racine: &Path, element: &Element) -> Result<(), Erreur> {
    let Some(rayon) = rayons(element.rayon).next() else { return Ok(()) };
    let (Ok(ancienne), Ok(voulue)) = (dans(racine, &dossier(&element.id), &element.fichier), dans(lieu(racine), &rayon, &element.fichier)) else { return Ok(()) };
    if !ancienne.is_file() || voulue.symlink_metadata().is_ok() {
        return Ok(());
    }
    creer(lieu(racine), &rayon)?;
    pas().and_then(|()| fs::rename(ancienne, voulue)).map_err(disque)?;
    // Avec des preuves, il sert encore.
    let reste = racine.join(dossier(&element.id));
    if fs::read_dir(&reste).map_err(disque)?.next().is_none() { effacer_dossier(&reste).map_err(disque) } else { Ok(()) }
}

/// Les noms des fichiers de la bibliothèque. Un seul élément par nom, tous rayons confondus : il peut changer de rayon.
pub(super) struct Pris(HashSet<String>);

impl Pris {
    pub(super) fn par(elements: &BTreeMap<Id, Element>) -> Self {
        Self(elements.values().map(|e| plat(&e.fichier)).collect())
    }

    pub(super) fn contient(&self, nom: &str) -> bool {
        self.0.contains(&plat(nom))
    }
}

/// Ni les majuscules ni la façon d'écrire un accent ne séparent deux noms sur un Mac ou sous Windows.
pub(super) fn plat(nom: &str) -> String {
    compose(nom).to_lowercase()
}

pub(super) fn preuve(racine: &Path, element: &Id, preuve: &Preuve) -> Result<PathBuf, Erreur> {
    dans(racine, &dossier_des_preuves(element), &preuve.fichier)
}

pub(crate) struct Present {
    pub chemin: PathBuf,
    pub trace: Trace,
    /// Un service de synchronisation n'en garde que le nom ici : le lire le téléchargerait.
    pub en_ligne: bool,
}

/// Là, et de la taille notée : une copie coupée ou un partage en cours n'en a que le début.
pub(crate) fn present(place: Result<PathBuf, Erreur>, octets: u64) -> Option<Present> {
    let chemin = place.ok()?;
    let infos = chemin.symlink_metadata().ok().filter(|infos| infos.is_file() && infos.len() == octets)?;
    Some(Present { chemin, trace: Trace::new(&infos), en_ligne: dans_le_nuage(&infos) })
}
