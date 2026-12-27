//! Un vrai verrou du système : libéré tout seul si l'appli meurt.
use regie_langues::dit;
use crate::chemins::{morceau, Sorte};
use crate::erreurs::{disque, pas_sur_ce_disque, refus};
use regie_formats::{CodeErreur, Erreur};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

pub(crate) const NOM: &str = ".verrou";

/// Le dossier est à nous tant que cette valeur existe. `None` : son disque ne connaît pas les verrous.
pub(crate) struct Verrou(Option<File>);

impl Drop for Verrou {
    /// Fermer le fichier ne suffit pas : un programme en train de démarrer en a, un court instant, une copie ouverte.
    fn drop(&mut self) {
        if let Some(Err(panne)) = self.0.as_ref().map(File::unlock) {
            eprintln!("verrou non rendu : {:?}", panne.kind());
        }
    }
}

pub(crate) fn prendre(dossier: &Path) -> Result<Verrou, Erreur> {
    let lieu = morceau(dossier, NOM, Sorte::Fichier)?;
    let fichier = OpenOptions::new().create(true).truncate(false).write(true).open(lieu).map_err(disque)?;
    Ok(Verrou(tenu(fichier.try_lock())?.then_some(fichier)))
}

/// Sans verrou possible, l'atelier s'ouvre quand même : sur un tel disque, il ne s'ouvrirait jamais.
fn tenu(essai: Result<(), TryLockError>) -> Result<bool, Erreur> {
    match essai {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Err(refus(CodeErreur::Occupe, dit!("Ce dossier est déjà ouvert dans une autre fenêtre de Régie. Ferme-la, puis réessaie."))),
        Err(TryLockError::Error(panne)) if pas_sur_ce_disque(&panne) => {
            eprintln!("atelier ouvert sans verrou : son disque n'en connaît pas");
            Ok(false)
        }
        Err(TryLockError::Error(panne)) => Err(disque(panne)),
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::io::{Error, ErrorKind};

    #[test]
    fn seul_un_disque_sans_verrous_s_en_passe() {
        let rendu = |panne: Error| tenu(Err(TryLockError::Error(panne))).map_err(|e| e.code);
        assert_eq!(rendu(ErrorKind::Unsupported.into()), Ok(false));
        for panne in [ErrorKind::PermissionDenied, ErrorKind::TimedOut, ErrorKind::Other] {
            assert_eq!(rendu(panne.into()), Err(CodeErreur::Disque));
        }
        assert_eq!(tenu(Err(TryLockError::WouldBlock)).unwrap_err().code, CodeErreur::Occupe);
    }

    /// Le vrai refus du système : sur Mac, un tuyau ne se verrouille pas plus qu'un tel disque.
    #[cfg(target_os = "macos")]
    #[test]
    fn le_refus_du_mac_est_reconnu() {
        let (tuyau, _bout) = std::io::pipe().unwrap();
        assert_eq!(tenu(File::from(std::os::fd::OwnedFd::from(tuyau)).try_lock()), Ok(false));
    }
}
