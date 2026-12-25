//! Refuser avant de commencer ce qui ne tiendra pas sur le disque.
use crate::erreurs::disque;
use regie_formats::Erreur;
use std::io::ErrorKind;
use std::path::Path;

/// De quoi laisser respirer l'ordinateur, et ce que les estimations oublient.
pub(crate) const MARGE: u64 = 64 * 1024 * 1024;

/// `besoins` : les octets à écrire dans chaque dossier. Deux dossiers du même disque se partagent sa place.
pub(crate) fn verifier(besoins: &[(&Path, u64)]) -> Result<(), Erreur> {
    for (dossier, _) in besoins {
        let ensemble = besoins.iter().filter(|(autre, _)| meme_disque(dossier, autre)).map(|(_, octets)| octets).sum::<u64>();
        if libre(dossier).is_some_and(|libre| libre < ensemble.saturating_add(MARGE)) {
            return Err(disque(ErrorKind::StorageFull.into()));
        }
    }
    Ok(())
}

#[cfg(unix)]
fn meme_disque(un: &Path, autre: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    matches!((un.metadata(), autre.metadata()), (Ok(un), Ok(autre)) if un.dev() == autre.dev())
}

/// Dans le doute, le même : on demande plus de place, jamais moins.
#[cfg(not(unix))]
fn meme_disque(_un: &Path, _autre: &Path) -> bool {
    true
}

/// Rien quand le système ne le dit pas : la pose échouera en route, proprement, si la place manque.
fn libre(dossier: &Path) -> Option<u64> {
    #[cfg(test)]
    if let Some(libre) = essai::LIBRE.get() {
        return Some(libre);
    }
    #[cfg(target_os = "macos")]
    return rustix::fs::statvfs(dossier).ok().map(|d| d.f_bavail.saturating_mul(d.f_frsize));
    // Sous Windows, réserver le brouillon entier dès sa création fait déjà ce refus.
    #[cfg(not(target_os = "macos"))]
    return Some(dossier).and(None);
}

/// La place que les essais font croire.
#[cfg(test)]
pub(crate) mod essai {
    use std::cell::Cell;
    thread_local! { pub(super) static LIBRE: Cell<Option<u64>> = const { Cell::new(None) }; }

    pub(crate) fn place_libre(octets: Option<u64>) {
        LIBRE.set(octets);
    }
}
