//! Des fichiers lâchés sur la fenêtre : autorisés ici, puis annoncés. Les écrans n'autorisent aucun chemin.
use regie_commandes::Regie;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

pub(crate) fn recevoir(appli: &AppHandle, chemins: Vec<PathBuf>) {
    let Some(regie) = appli.try_state::<Arc<Regie>>() else { return };
    // Un glisser parti de la fenêtre et relâché dessus arrive aussi ici, vide quand ce n'est pas un fichier.
    if chemins.is_empty() {
        return;
    }
    let (regie, appli) = (regie.inner().clone(), appli.clone());
    tauri::async_runtime::spawn_blocking(move || match regie.autoriser(&chemins) {
        Ok(lieux) => {
            if let Err(cause) = appli.emit("regie-depot", lieux) {
                eprintln!("dépôt non annoncé : {cause}");
            }
        }
        Err(erreur) => crate::demarrage::dire(&appli, &erreur.message, || {}),
    });
}
