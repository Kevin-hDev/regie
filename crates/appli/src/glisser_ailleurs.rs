//! Jetable : disparaît quand le glisser d'un fichier hors de la fenêtre sera écrit pour Windows et Linux.
use regie_formats::{CodeErreur, Erreur};
use std::path::PathBuf;
use tauri::WebviewWindow;

pub(crate) fn commencer(_fenetre: &WebviewWindow, _fichiers: Vec<PathBuf>) -> Result<(), Erreur> {
    Err(Erreur::new(CodeErreur::Interne, "Montre le fichier dans son dossier, puis glisse-le de là."))
}
