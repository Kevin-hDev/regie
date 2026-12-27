//! D'où un fichier fabriqué est parti. Le travail dure : à la fin, Régie a pu ouvrir un autre atelier, ou un autre dossier de vidéos.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::etat::{ouvrir, Etat};
use regie_formats::{CodeErreur, Erreur, Id};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub(crate) struct Origine {
    pub atelier: PathBuf,
    /// Le dossier de la source, déjà résolu.
    pub racine: PathBuf,
    pub video: Id,
}

impl Origine {
    /// Sous le verrou, dans le même atelier et la même source, ou un refus : ailleurs, la même vidéo peut en être une autre.
    pub(crate) fn rouvrir<T>(&self, etat: &Mutex<Etat>, donnees: &Path, faire: impl FnOnce(&mut Atelier) -> Result<T, Erreur>) -> Result<T, Erreur> {
        let mut etat = ouvrir(etat)?;
        let sources = etat.sources();
        let atelier = etat.atelier(donnees)?;
        if atelier.racine != self.atelier || sources.racine(&atelier.video(&self.video)?.source)? != self.racine {
            return Err(refus(CodeErreur::ChangeAilleurs, dit!("Un dossier de Régie a changé pendant ce travail. Reviens à cette vidéo, puis recommence.")));
        }
        faire(atelier)
    }
}
