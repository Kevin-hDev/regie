//! Ce que `Regie` garde en mémoire, et comment elle y retrouve l'atelier et les sources.
use crate::atelier::{self, Atelier};
use crate::autorisations::Autorisations;
use crate::chemins::resoudre;
use crate::erreurs::refus;
use regie_formats::{CodeErreur, Erreur, Evenement, Fiche, Id, ReglagesOrdinateur};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) struct Etat {
    pub ferme: bool,
    pub autorisations: Autorisations,
    pub reglages: ReglagesOrdinateur,
    pub atelier: Option<Atelier>,
    /// Annoncés une fois le verrou de l'état rendu.
    pub annonces: Vec<Evenement>,
}

/// Où sont les sources sur cet ordinateur.
pub(crate) struct Sources(BTreeMap<Id, String>);

impl Sources {
    pub(crate) fn racine(&self, source: &Id) -> Result<PathBuf, Erreur> {
        let lieu = self.0.get(source).and_then(|l| Path::new(l).canonicalize().ok()).filter(|l| l.is_dir());
        lieu.ok_or_else(|| refus(CodeErreur::SourceAbsente, "Le dossier de cette vidéo n'est pas là. Branche le disque, ou désigne à nouveau le dossier."))
    }

    pub(crate) fn fichier(&self, fiche: &Fiche, relatif: &str) -> Result<PathBuf, Erreur> {
        resoudre(&self.racine(&fiche.source)?, relatif)
    }
}

impl Etat {
    pub(crate) fn sources(&self) -> Sources {
        Sources(self.reglages.sources.clone())
    }

    /// L'atelier ouvert ; l'ouvre à la première demande, à l'emplacement noté.
    pub(crate) fn atelier(&mut self, donnees: &Path) -> Result<&mut Atelier, Erreur> {
        if self.atelier.is_none() {
            let racine = self.reglages.atelier.as_ref().map(PathBuf::from).filter(|r| r.join("atelier.json").is_file());
            let racine = racine.ok_or_else(pas_d_atelier)?;
            self.atelier = Some(atelier::ouvrir(&racine, donnees)?);
        }
        self.atelier.as_mut().ok_or_else(pas_d_atelier)
    }
}

fn pas_d_atelier() -> Erreur {
    refus(CodeErreur::PasDAtelier, "Aucun atelier n'est ouvert. Choisis d'abord ton dossier Régie.")
}
