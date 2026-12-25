//! Ce qu'on a lu une fois du contenu d'un fichier, et qu'on ne relit pas tant qu'il ne bouge pas.
use super::Medias;
use crate::cache::cle;
use crate::chemins::lire_borne;
use crate::programmes::Echec;
use crate::sources::Trace;
use regie_formats::Mesures;
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// En chiffres hexadécimaux, une SHA-256.
const EMPREINTE_OCTETS: u64 = 64;

impl Medias {
    pub(crate) fn mesurer_un(&self, chemin: &Path, arret: &AtomicBool) -> Result<Mesures, Echec> {
        super::mesurer(&self.programmes, chemin, arret)
    }

    /// L'empreinte retenue tant que la taille et la date du fichier tiennent.
    pub(crate) fn empreinte_retenue(&self, chemin: &Path, trace: Trace) -> Option<String> {
        let note = self.cache.trouver(&cle_de(chemin, trace), "sha256")?;
        self.cache.servi(&note);
        lire_borne(&note, EMPREINTE_OCTETS).ok().and_then(|lue| String::from_utf8(lue).ok())
    }

    /// Lit le fichier en entier, et retient ce qu'il a trouvé.
    pub(crate) fn empreinte(&self, chemin: &Path, trace: Trace, arret: &AtomicBool) -> Result<String, Echec> {
        let empreinte = crate::fabriques::empreinte(chemin, arret)?;
        self.cache.fabriquer(&cle_de(chemin, trace), "sha256", |sortie| fs::write(sortie, &empreinte))?;
        Ok(empreinte)
    }
}

fn cle_de(chemin: &Path, trace: Trace) -> String {
    cle("empreinte 1", chemin, trace.octets, trace.modifie)
}
