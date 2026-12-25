//! Ce qu'on a lu une fois du contenu d'un fichier, et qu'on ne relit pas tant que sa taille et sa date tiennent.
use super::Medias;
use crate::cache::{cle, Cache};
use crate::chemins::lire_borne;
use crate::erreurs::remettre;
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
}

/// Sans lire le fichier : `None` s'il ne l'a jamais été.
pub(crate) fn empreinte_retenue(cache: &Cache, chemin: &Path, trace: Trace) -> Option<String> {
    let note = cache.trouver(&cle_de(chemin, trace), "sha256")?;
    cache.servi(&note);
    lire_borne(&note, EMPREINTE_OCTETS).ok().and_then(|lue| String::from_utf8(lue).ok())
}

/// Lit le fichier en entier, et retient ce qu'il a trouvé.
pub(crate) fn empreinte_lue(cache: &Cache, chemin: &Path, trace: Trace, arret: &AtomicBool) -> Result<String, Echec> {
    let empreinte = crate::fabriques::empreinte(chemin, arret)?;
    retenir_empreinte(cache, chemin, trace, &empreinte);
    Ok(empreinte)
}

/// Un cache qu'on ne peut pas écrire ne dit rien du fichier : il se relira la prochaine fois.
pub(crate) fn retenir_empreinte(cache: &Cache, chemin: &Path, trace: Trace, empreinte: &str) {
    if let Err(panne) = cache.fabriquer(&cle_de(chemin, trace), "sha256", |sortie| fs::write(sortie, empreinte)) {
        remettre(panne.kind());
    }
}

fn cle_de(chemin: &Path, trace: Trace) -> String {
    cle("empreinte 1", chemin, trace.octets, trace.modifie)
}
