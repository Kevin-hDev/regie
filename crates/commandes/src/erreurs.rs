//! Les refus que plusieurs domaines prononcent, et le détail technique gardé pour le journal.
use regie_langues::dit;
use regie_formats::{CodeErreur, Erreur};
use std::cell::Cell;
use std::io::ErrorKind;

thread_local! {
    static DETAIL: Cell<Option<ErrorKind>> = const { Cell::new(None) };
    static REMIS: Cell<Option<ErrorKind>> = const { Cell::new(None) };
}

pub(crate) fn refus(code: CodeErreur, message: &str) -> Erreur {
    Erreur::new(code, message)
}

/// Seule la sorte de la panne va au journal : le message du système peut nommer un fichier.
pub(crate) fn disque(panne: std::io::Error) -> Erreur {
    DETAIL.set(Some(panne.kind()));
    let message = match panne.kind() {
        ErrorKind::PermissionDenied if cfg!(target_os = "macos") => dit!("Le Mac refuse l'accès à ce dossier. Autorise Régie dans Réglages Système, Confidentialité et sécurité, Fichiers et dossiers, puis recommence."),
        ErrorKind::PermissionDenied => dit!("L'ordinateur refuse l'accès à ce dossier. Vérifie que ton compte a les droits pour le lire et y écrire, puis recommence."),
        ErrorKind::StorageFull => dit!("Le disque est plein. Libère de la place, puis recommence."),
        ErrorKind::ReadOnlyFilesystem => dit!("Ce disque est en lecture seule. Choisis un autre emplacement."),
        _ => dit!("Le disque n'a pas répondu comme prévu. Vérifie qu'il est branché, puis recommence."),
    };
    refus(CodeErreur::Disque, message)
}

/// Ce que certains disques réseau ne savent pas faire. Rust laisse sans nom le code que le Mac rend dans ce cas.
pub(crate) fn pas_sur_ce_disque(panne: &std::io::Error) -> bool {
    #[cfg(target_os = "macos")]
    if panne.raw_os_error() == Some(rustix::io::Errno::NOTSUP.raw_os_error()) {
        return true;
    }
    panne.kind() == ErrorKind::Unsupported
}

pub(crate) fn detail() -> Option<ErrorKind> {
    DETAIL.take()
}

/// L'action est faite, il ne restait qu'à ranger derrière elle : dire « raté » ferait recommencer, ou reprendre, ce qui est écrit.
/// Le même rangement se refait à la prochaine action.
pub(crate) fn ranger_plus_tard(rangement: Result<(), Erreur>) {
    if rangement.is_err() {
        remettre(detail().unwrap_or(ErrorKind::Other));
    }
}

/// Pour le journal : une action réussie à qui il manque quelque chose, un rangement à refaire ou une étiquette qui n'a pas suivi.
pub(crate) fn remettre(panne: ErrorKind) {
    REMIS.set(Some(panne));
}

pub(crate) fn remis() -> Option<String> {
    REMIS.take().map(|panne| format!("rangement remis {panne:?}"))
}

pub(crate) fn video_introuvable() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Cette vidéo n'est plus là. Reviens à la liste."))
}

pub(crate) fn fichier_introuvable() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Ce fichier n'est plus là. Vérifie qu'il n'a pas été déplacé, puis recommence."))
}

pub(crate) fn change_ailleurs() -> Erreur {
    refus(CodeErreur::ChangeAilleurs, dit!("Quelque chose a changé ailleurs entre-temps. Regarde la version actuelle, puis recommence."))
}

pub(crate) fn trop_recent() -> Erreur {
    refus(CodeErreur::FichierIllisible, dit!("Ceci vient d'une version plus récente de Régie. Mets Régie à jour pour le modifier."))
}
