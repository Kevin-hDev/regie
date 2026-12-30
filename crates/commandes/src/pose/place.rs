//! Refuser avant de commencer ce qui ne tiendra pas sur le disque.
use crate::erreurs::{disque, refus};
use regie_formats::{CodeErreur, Erreur};
use regie_langues::dit;
use std::io::ErrorKind;
use std::path::Path;

/// De quoi laisser respirer l'ordinateur, et ce que les estimations oublient.
pub(crate) const MARGE: u64 = 64 * 1024 * 1024;

/// Où arrêter un programme qui écrit : un petit fichier très compressé peut en donner un énorme. `attendu` : ce que le
/// fichier fabriqué pèse au plus, d'ordinaire.
pub(crate) fn octets_max(attendu: u64) -> u64 {
    attendu.saturating_mul(2).saturating_add(MARGE)
}

/// FFmpeg arrivé à cette taille s'arrête sans le dire : ce qu'il a écrit est coupé, et ne se livre pas.
pub(crate) fn trop_gros() -> Erreur {
    refus(CodeErreur::FichierIllisible, dit!("Le fichier fabriqué devenait bien plus gros que prévu, Régie ne l'a pas gardé. Exporte d'abord le fichier de départ avec un autre programme, puis recommence."))
}

/// Le son d'une vidéo, brut, le temps de le mélanger.
pub(crate) fn du_brouillon(duree_s: f64) -> u64 {
    super::echantillon(duree_s) * super::brouillon::OCTETS_PAR_TRAME
}

pub(crate) fn verifier(besoins: &[(&Path, u64)]) -> Result<(), Erreur> {
    if manque(besoins) > 0 { Err(disque(ErrorKind::StorageFull.into())) } else { Ok(()) }
}

/// En gigaoctets, arrondis au dixième supérieur.
pub(crate) fn en_go(octets: u64) -> String {
    format!("{:.1}", (octets as f64 / 1e8).ceil() / 10.0).replace('.', regie_langues::virgule())
}

/// Les octets qui manquent au disque le plus en peine. `besoins` : ceux à écrire dans chaque dossier. Deux dossiers du même disque se
/// partagent sa place.
pub(crate) fn manque(besoins: &[(&Path, u64)]) -> u64 {
    let du_disque = |dossier: &Path| {
        let ensemble = besoins.iter().filter(|(autre, _)| meme_disque(dossier, autre)).map(|(_, octets)| octets).sum::<u64>();
        libre(dossier).map_or(0, |libre| ensemble.saturating_add(MARGE).saturating_sub(libre))
    };
    besoins.iter().map(|(dossier, _)| du_disque(dossier)).max().unwrap_or(0)
}

#[cfg(unix)]
pub(crate) fn meme_disque(un: &Path, autre: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    matches!((un.metadata(), autre.metadata()), (Ok(un), Ok(autre)) if un.dev() == autre.dev())
}

/// Dans le doute, le même : on demande plus de place, jamais moins.
#[cfg(not(unix))]
pub(crate) fn meme_disque(_un: &Path, _autre: &Path) -> bool {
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

    #[cfg(unix)]
    pub(crate) fn place_libre(octets: Option<u64>) {
        LIBRE.set(octets);
    }
}
