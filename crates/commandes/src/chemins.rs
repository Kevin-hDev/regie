//! Résoudre et comparer : rien venu d'un écran ne touche le disque sans passer ici.
use crate::erreurs::{disque, fichier_introuvable, refus};
use regie_formats::{CodeErreur, Erreur};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

fn hors_limites() -> Erreur {
    refus(CodeErreur::HorsLimites, "Ce fichier est hors des dossiers que tu as choisis. Régie n'y touche pas.")
}

/// Relatif, sans `..`, résolu liens compris, puis comparé à la racine.
pub(crate) fn resoudre(racine: &Path, relatif: &str) -> Result<PathBuf, Erreur> {
    resoudre_dans(&racine.canonicalize().map_err(disque)?, relatif)
}

/// `racine` : déjà résolue. Résoudre mille fichiers d'une même source ne la résout qu'une fois.
pub(crate) fn resoudre_dans(racine: &Path, relatif: &str) -> Result<PathBuf, Erreur> {
    let chemin = Path::new(relatif);
    let simple = !relatif.is_empty() && !relatif.contains('\0') && chemin.components().all(|c| matches!(c, Component::Normal(_)));
    if !simple {
        return Err(hors_limites());
    }
    let reel = racine.join(chemin).canonicalize().map_err(|panne| match panne.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => fichier_introuvable(),
        _ => disque(panne),
    })?;
    if reel.starts_with(racine) {
        Ok(reel)
    } else {
        Err(hors_limites())
    }
}

/// Le chemin réel d'un dossier qui n'existe pas forcément encore : liens résolus sur ce qui existe.
pub(crate) fn reel(chemin: &Path) -> Option<PathBuf> {
    if !chemin.is_absolute() || chemin.components().any(|c| c == Component::ParentDir) {
        return None;
    }
    let existant = chemin.ancestors().find(|a| a.exists())?;
    let base = existant.canonicalize().ok()?;
    let reste = chemin.strip_prefix(existant).ok()?;
    Some(if reste.as_os_str().is_empty() { base } else { base.join(reste) })
}
