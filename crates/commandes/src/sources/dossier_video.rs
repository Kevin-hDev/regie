//! Le dossier d'une vidéo que Régie crée. Tant que sa fiche n'est pas écrite, il est repris avec cette valeur : recommencer ne
//! crée pas « Titre 2 ».
use super::releve::jamais_releve;
use crate::atelier::Atelier;
use crate::ecriture::{effacer_dossier, pas};
use crate::erreurs::remettre;
use crate::reconnaitre::compose;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::Source;
use std::collections::HashSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) struct DossierVideo {
    pub nom: String,
    /// Du plus haut au plus profond.
    crees: Vec<PathBuf>,
}

impl DossierVideo {
    /// `dans` : relatif à la source, vide pour elle-même. `nom` : déjà nettoyé. `dedans` : ses sous-dossiers.
    pub(super) fn creer(atelier: &Atelier, source: &Source, racine: &Path, dans: &str, nom: &str, dedans: &[&str]) -> io::Result<Self> {
        let mut cree = Self { nom: String::new(), crees: Vec::new() };
        // Le dossier qui range les nouvelles vidéos peut manquer encore : il repart avec le reste si la création échoue.
        if !dans.is_empty() && !racine.join(dans).is_dir() {
            pas()?;
            fs::create_dir(racine.join(dans))?;
            cree.crees.push(racine.join(dans));
        }
        cree.nom = dossier_libre(atelier, source, racine, dans, nom)?;
        let place = racine.join(&cree.nom);
        cree.crees.push(place.clone());
        for sous_dossier in dedans {
            pas()?;
            fs::create_dir(place.join(sous_dossier))?;
            cree.crees.push(place.join(sous_dossier));
        }
        Ok(cree)
    }

    /// Sa fiche est écrite, ou le sera.
    pub(super) fn garder(&mut self) {
        self.crees.clear();
    }
}

impl Drop for DossierVideo {
    /// Vides seulement : quelqu'un a pu y poser un fichier entre-temps, et celui-là ne s'efface pas.
    fn drop(&mut self) {
        for dossier in self.crees.iter().rev() {
            if let Err(reste) = effacer_dossier(dossier) {
                remettre(reste.kind());
            }
        }
    }
}

/// Crée le dossier sous le premier nom libre : « Titre », « Titre 2 »… Jamais celui d'une autre vidéo, même disparu du disque :
/// suivie ou retirée puis rendue, elle retrouverait là les fichiers de celle-ci.
fn dossier_libre(atelier: &Atelier, source: &Source, racine: &Path, dans: &str, nom: &str) -> io::Result<String> {
    let plat = |nom: &str| compose(nom).to_lowercase();
    let suivies = atelier.fiches.par_id.values().filter(|f| f.source == source.id).map(|f| &f.dossier);
    let pris: HashSet<String> = suivies.chain(&source.ignores).map(|d| plat(d)).collect();
    let premier = std::iter::once(nom.to_owned());
    for essai in premier.chain((2..).map(|n| format!("{nom} {n}"))).take(VIDEOS_MAX) {
        if jamais_releve(&essai) {
            continue;
        }
        let essai = if dans.is_empty() { essai } else { format!("{dans}/{essai}") };
        if pris.contains(&plat(&essai)) {
            continue;
        }
        pas()?;
        match fs::create_dir(racine.join(&essai)) {
            Ok(()) => return Ok(essai),
            Err(panne) if panne.kind() == ErrorKind::AlreadyExists => {}
            Err(panne) => return Err(panne),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}
