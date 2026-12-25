//! Résoudre et comparer : rien venu d'un écran ne touche le disque sans passer par `resoudre`,
//! et rien de l'atelier, qui peut venir de quelqu'un d'autre, sans passer par `morceau`.
use crate::erreurs::{disque, fichier_introuvable, refus};
use regie_formats::{CodeErreur, Erreur};
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::{Component, Path, PathBuf};

fn hors_limites() -> Erreur {
    refus(CodeErreur::HorsLimites, "Ce fichier est hors des dossiers que tu as choisis. Régie n'y touche pas.")
}

fn simple(relatif: &str) -> bool {
    !relatif.is_empty() && !relatif.contains('\0') && Path::new(relatif).components().all(|c| matches!(c, Component::Normal(_)))
}

/// Relatif, sans `..`, résolu liens compris, puis comparé à la racine.
pub(crate) fn resoudre(racine: &Path, relatif: &str) -> Result<PathBuf, Erreur> {
    resoudre_dans(&racine.canonicalize().map_err(disque)?, relatif)
}

/// `racine` : déjà résolue. Résoudre mille fichiers d'une même source ne la résout qu'une fois.
pub(crate) fn resoudre_dans(racine: &Path, relatif: &str) -> Result<PathBuf, Erreur> {
    if !simple(relatif) {
        return Err(hors_limites());
    }
    let reel = racine.join(relatif).canonicalize().map_err(|panne| match panne.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => fichier_introuvable(),
        _ => disque(panne),
    })?;
    if reel.starts_with(racine) {
        Ok(reel)
    } else {
        Err(hors_limites())
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Sorte {
    Fichier,
    Dossier,
}

/// Où est un morceau de l'atelier, qu'il existe ou non. Un lien (ou une jonction de Windows) mènerait hors de lui :
/// refusé à chaque étage. La racine, elle, peut en être un : l'utilisateur l'a choisie.
pub(crate) fn morceau(racine: &Path, relatif: &str, sorte: Sorte) -> Result<PathBuf, Erreur> {
    if !simple(relatif) {
        return Err(hors_limites());
    }
    let mut chemin = racine.to_owned();
    let mut etages = Path::new(relatif).components().peekable();
    while let Some(etage) = etages.next() {
        chemin.push(etage);
        let attendue = if etages.peek().is_some() { Sorte::Dossier } else { sorte };
        match chemin.symlink_metadata() {
            Ok(infos) if attendue == Sorte::Dossier && infos.is_dir() || attendue == Sorte::Fichier && infos.is_file() => {}
            Ok(_) => return Err(refus(CodeErreur::HorsLimites, "Un raccourci, ou autre chose, a pris la place d'un fichier ou d'un dossier de cet atelier. Régie n'y touche pas : il pourrait mener à tes autres fichiers. Récupère une copie de sauvegarde de l'atelier, ou choisis un autre dossier.")),
            Err(panne) if matches!(panne.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
            Err(panne) => return Err(disque(panne)),
        }
    }
    Ok(chemin)
}

/// Un fichier ordinaire, vérifié avant de l'ouvrir : ouvrir un tube attendrait pour toujours. Trop gros : `FileTooLarge`.
pub(crate) fn lire_borne(fichier: &Path, max: u64) -> io::Result<Vec<u8>> {
    let infos = fichier.metadata()?;
    if !infos.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    let mut octets = Vec::new();
    if infos.len() <= max {
        File::open(fichier)?.take(max + 1).read_to_end(&mut octets)?;
    }
    // Il a pu grossir pendant la lecture.
    if infos.len() > max || octets.len() as u64 > max {
        return Err(ErrorKind::FileTooLarge.into());
    }
    Ok(octets)
}

/// Le contenu d'un morceau de l'atelier. `None` : absent.
pub(crate) fn lire_morceau(racine: &Path, relatif: &str, max: u64) -> Result<Option<Vec<u8>>, Erreur> {
    match lire_borne(&morceau(racine, relatif, Sorte::Fichier)?, max) {
        Ok(octets) => Ok(Some(octets)),
        Err(panne) if panne.kind() == ErrorKind::NotFound => Ok(None),
        Err(panne) if panne.kind() == ErrorKind::FileTooLarge => Err(refus(CodeErreur::FichierIllisible, "Un fichier de l'atelier est trop gros : Régie ne l'a pas écrit ainsi. Récupère une copie de sauvegarde de l'atelier.")),
        Err(panne) => Err(disque(panne)),
    }
}

/// Ce que pèse un morceau de l'atelier, sans l'ouvrir. `None` : absent, ou pas un fichier.
pub(crate) fn poids(racine: &Path, relatif: &str) -> Option<u64> {
    Some(morceau(racine, relatif, Sorte::Fichier).ok()?.metadata().ok()?.len())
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
