//! Où est l'exemple, et comment savoir que ce qu'on y trouve est bien lui.
use crate::atelier::{vide, DONNEES, PRINCIPAL};
use crate::chemins::lire_borne;
use crate::ecriture::ecrire;
use crate::erreurs::disque;
use regie_formats::bornes::FICHE_OCTETS;
use regie_formats::Erreur;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(super) const MARQUE: &str = "exemple-regie.json";
pub(super) const ATELIER: &str = "Regie";
const VERSION_MARQUE: u32 = 1;

/// Tout est sous `racine`, un chemin fixe : aucune partie n'en vient d'un écran ni d'un fichier.
pub(crate) struct Place {
    pub racine: PathBuf,
    pub atelier: PathBuf,
    pub videos: PathBuf,
    /// Le dossier de données de l'exemple : ses reprises ne se mêlent pas à celles de l'utilisateur.
    pub ordinateur: PathBuf,
    /// Hors de `racine` : les fichiers que l'utilisateur avait mis dans l'exemple. Régie n'y efface jamais rien.
    pub garde: PathBuf,
}

/// Écrite avant tout le reste, retirée après : sans elle, le dossier n'est pas à nous.
#[derive(Serialize, Deserialize)]
pub(super) struct Marque {
    version: u32,
    /// Ce que Régie a posé dans `videos` et dans la bibliothèque : chemin relatif à la racine, séparé par des « / ».
    pub poses: BTreeMap<String, Pose>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Pose {
    pub octets: u64,
    pub empreinte: String,
}

impl Marque {
    pub(super) fn new(poses: BTreeMap<String, Pose>) -> Self {
        Self { version: VERSION_MARQUE, poses }
    }
}

pub(super) enum Trouve {
    Rien,
    Exemple(Marque),
    /// Un lien, un fichier, ou un dossier sans notre marque.
    Autre,
}

/// Un lien vers un dossier n'en est pas un : ce qu'il y a au bout n'est pas à nous.
pub(super) fn vrai_dossier(chemin: &Path) -> bool {
    chemin.symlink_metadata().is_ok_and(|m| m.is_dir())
}

impl Place {
    pub(crate) fn dans(donnees: &Path) -> Self {
        // Réel, comme tout emplacement que l'utilisateur choisit : c'est entre chemins réels qu'on les compare.
        let donnees = dunce::canonicalize(donnees).unwrap_or_else(|_| donnees.to_owned());
        let racine = donnees.join("exemple");
        Self { garde: donnees.join("exemple-garde"), atelier: racine.join(ATELIER), videos: racine.join(super::contenu::NOM), ordinateur: racine.join("ordinateur"), racine }
    }

    pub(super) fn regarder(&self) -> Result<Trouve, Erreur> {
        match self.racine.symlink_metadata() {
            Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(Trouve::Rien),
            Err(panne) => return Err(disque(panne)),
            Ok(m) if !m.is_dir() => return Ok(Trouve::Autre),
            Ok(_) => {}
        }
        match lire_borne(&self.racine.join(MARQUE), FICHE_OCTETS) {
            Ok(octets) => Ok(serde_json::from_slice(&octets).map_or(Trouve::Autre, Trouve::Exemple)),
            Err(panne) if panne.kind() == ErrorKind::NotFound => Ok(if vide(&self.racine)? { Trouve::Rien } else { Trouve::Autre }),
            Err(panne) if matches!(panne.kind(), ErrorKind::InvalidInput | ErrorKind::FileTooLarge) => Ok(Trouve::Autre),
            Err(panne) => Err(disque(panne)),
        }
    }

    pub(super) fn marquer(&self, marque: &Marque) -> Result<(), Erreur> {
        let octets = serde_json::to_vec(marque).map_err(|e| disque(e.into()))?;
        ecrire(&self.racine.join(MARQUE), &octets).map_err(disque)
    }

    /// On peut y travailler : ce n'est ni un reste, ni un dossier qui en a pris la place.
    /// Celui d'une Régie d'avant « Données de Régie » ne l'est pas : il se refait, plutôt que de se convertir.
    pub(crate) fn entiere(&self) -> bool {
        matches!(self.regarder(), Ok(Trouve::Exemple(_))) && vrai_dossier(&self.atelier) && self.atelier.join(DONNEES).join(PRINCIPAL).is_file()
    }
}
