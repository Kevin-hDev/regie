//! Un fichier hors de l'atelier qu'une annulation doit rendre, effacer ou recréer : noté avec le reste, pour finir avec lui.
//! La note reste sur cet ordinateur (voir `intention`) ; ce qui vient de l'historique, lui, est vérifié avant d'arriver ici.
use crate::chemins::{lire_borne, lire_morceau};
use crate::ecriture::{ecrire, effacer};
use crate::reperes::empreinte;
use regie_formats::bornes::TEXTE_OCTETS;
use serde::{Deserialize, Serialize};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// Un texte, ou une couverture : ce que Régie rend ne pèse jamais plus.
pub(super) const DEHORS_OCTETS: u64 = TEXTE_OCTETS as u64;

#[derive(Serialize, Deserialize)]
pub(super) struct Dehors {
    pub cible: PathBuf,
    /// L'empreinte du fichier avant et après. `None` : il n'existe pas.
    pub avant: Option<String>,
    pub apres: Option<String>,
    /// Où l'atelier garde ses nouveaux octets. `None` : il est vide, ou s'efface.
    pub garde: Option<String>,
}

/// L'empreinte de ce fichier, `None` s'il n'existe pas. Un tube, un dossier ou un fichier trop gros : une panne.
pub(super) fn etat(cible: &Path) -> io::Result<Option<String>> {
    match lire_borne(cible, DEHORS_OCTETS) {
        // Un lien vers un fichier absent est déjà quelque chose.
        Err(panne) if panne.kind() == ErrorKind::NotFound && cible.symlink_metadata().is_err() => Ok(None),
        lu => lu.map(|octets| Some(empreinte(&octets))),
    }
}

impl Dehors {
    pub(super) fn efface(&self) -> bool {
        self.apres.is_none()
    }

    /// Le fichier est à l'utilisateur : changé par un autre programme entre la vérification et ici, il reste tel quel.
    /// Vrai s'il est maintenant dans l'état voulu.
    pub(super) fn faire(&self, atelier: &Path) -> io::Result<bool> {
        let actuel = etat(&self.cible)?;
        if actuel == self.apres || actuel != self.avant {
            return Ok(actuel == self.apres);
        }
        let Some(apres) = &self.apres else { return effacer(&self.cible).map(|()| true) };
        let octets = match &self.garde {
            Some(garde) => lire_morceau(atelier, garde, DEHORS_OCTETS).ok().flatten().unwrap_or_default(),
            None => Vec::new(),
        };
        if empreinte(&octets) != *apres {
            return Ok(false);
        }
        ecrire(&self.cible, &octets).map(|()| true)
    }
}
