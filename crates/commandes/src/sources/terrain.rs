//! Un relevé rangé pour y chercher un fichier par son chemin ou sa taille.
use super::releve::{lignee, relatif, Fichier, Releve};
use crate::chemins::resoudre_dans;
use crate::reconnaitre::compose;
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

pub(crate) struct Terrain<'t> {
    pub racine: &'t Path,
    pub releve: &'t Releve,
    par_chemin: HashMap<Cow<'t, str>, &'t Fichier>,
    par_taille: HashMap<u64, Vec<&'t Fichier>>,
    dossiers: HashMap<Cow<'t, str>, &'t str>,
}

#[derive(Clone, Copy)]
pub(crate) enum Place<'t> {
    Relevee(&'t Fichier),
    /// Là, mais où le relevé ne va pas : caché, trop profond, désigné à la main.
    HorsReleve,
    Absente,
}

impl<'t> Terrain<'t> {
    pub(crate) fn new(racine: &'t Path, releve: &'t Releve) -> Self {
        let mut terrain = Self { racine, releve, par_chemin: HashMap::new(), par_taille: HashMap::new(), dossiers: HashMap::new() };
        for fichier in &releve.fichiers {
            terrain.par_chemin.entry(compose(&fichier.chemin)).or_insert(fichier);
            terrain.par_taille.entry(fichier.octets).or_default().push(fichier);
            for dossier in lignee(fichier.parent()) {
                terrain.dossiers.entry(compose(dossier)).or_insert(dossier);
            }
        }
        terrain
    }

    pub(crate) fn fichier(&self, chemin: &str) -> Option<&'t Fichier> {
        self.par_chemin.get(&compose(chemin)).copied()
    }

    pub(crate) fn place(&self, chemin: &str) -> Place<'t> {
        if let Some(fichier) = self.fichier(chemin) {
            return Place::Relevee(fichier);
        }
        // Un disque qui ne distingue pas les majuscules : lui seul sait que « Film » et « film » sont le même.
        let Some(reel) = resoudre_dans(self.racine, chemin).ok().filter(|f| f.is_file()) else { return Place::Absente };
        relatif(self.racine, &reel).and_then(|r| self.fichier(&r)).map_or(Place::HorsReleve, Place::Relevee)
    }

    pub(crate) fn de_taille(&self, octets: u64) -> &[&'t Fichier] {
        self.par_taille.get(&octets).map_or(&[], Vec::as_slice)
    }

    /// Le chemin d'un sous-dossier tel qu'il est écrit sur le disque.
    pub(crate) fn dossier(&self, nom: &str) -> Option<&'t str> {
        self.dossiers.get(&compose(nom)).copied()
    }
}
