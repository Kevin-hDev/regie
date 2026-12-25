//! Ce qu'on sait déjà des fichiers, gardé d'un lancement à l'autre dans `mesures.json`. Le perdre ne coûte que de remesurer.
use crate::chemins::lire_borne;
use crate::ecriture::ecrire;
use regie_formats::Mesures;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// À changer avec ce qu'on demande à FFprobe : tout sera remesuré.
pub(super) const RECETTE: &str = "mesures 1";
const CONNUES_MAX: usize = 20_000;
/// Trois mille octets par fichier connu : bien plus que ce que Régie écrit.
const OCTETS_MAX: u64 = CONNUES_MAX as u64 * 3000;
const VERSION: u32 = 1;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Connue {
    /// `None` : ce n'est pas une vidéo que FFprobe sait lire.
    pub mesures: Option<Mesures>,
    /// FFmpeg n'a pas su en tirer une image : on ne réessaie pas tant que le fichier est le même.
    #[serde(default)]
    pub sans_affiche: bool,
    #[serde(skip)]
    servie: bool,
}

impl Connue {
    pub(super) fn new(mesures: Option<Mesures>, sans_affiche: bool) -> Self {
        Self { mesures, sans_affiche, servie: true }
    }

    pub(super) fn a_une_image(&self) -> bool {
        self.mesures.as_ref().is_some_and(|m| m.largeur.is_some())
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Fichier {
    version: u32,
    #[serde(default)]
    mesures: HashMap<String, Connue>,
}

pub(super) struct Connues {
    lieu: PathBuf,
    par_cle: HashMap<String, Connue>,
}

impl Connues {
    pub(super) fn lire(lieu: PathBuf) -> Self {
        let lu = lire_borne(&lieu, OCTETS_MAX).and_then(|octets| Ok(serde_json::from_slice::<Fichier>(&octets)?));
        let par_cle = match lu {
            Ok(fichier) if fichier.version == VERSION => fichier.mesures,
            Ok(_) => HashMap::new(),
            Err(panne) => {
                if panne.kind() != ErrorKind::NotFound {
                    eprintln!("mesures gardées illisibles, à refaire : {:?}", panne.kind());
                }
                HashMap::new()
            }
        };
        Self { lieu, par_cle }
    }

    pub(super) fn trouver(&mut self, cle: &str) -> Option<&Connue> {
        let connue = self.par_cle.get_mut(cle)?;
        connue.servie = true;
        Some(connue)
    }

    pub(super) fn garder(&mut self, cle: String, connue: Connue) {
        if self.par_cle.len() >= CONNUES_MAX {
            // Celles que personne n'a demandées depuis le lancement : des fichiers changés ou partis.
            self.par_cle.retain(|_, c| c.servie);
            if self.par_cle.len() >= CONNUES_MAX {
                self.par_cle.clear();
            }
        }
        self.par_cle.insert(cle, connue);
    }

    /// Le lieu et le contenu à écrire, pour le faire hors du verrou.
    pub(super) fn a_ecrire(&self) -> (PathBuf, serde_json::Result<Vec<u8>>) {
        #[derive(Serialize)]
        struct Vue<'a> {
            version: u32,
            mesures: &'a HashMap<String, Connue>,
        }
        (self.lieu.clone(), serde_json::to_vec(&Vue { version: VERSION, mesures: &self.par_cle }))
    }
}

pub(super) fn ecrire_connues(lieu: &Path, contenu: serde_json::Result<Vec<u8>>) {
    if let Err(panne) = contenu.map_err(Into::into).and_then(|c| ecrire(lieu, &c)) {
        eprintln!("mesures non gardées, elles seront refaites : {:?}", panne.kind());
    }
}
