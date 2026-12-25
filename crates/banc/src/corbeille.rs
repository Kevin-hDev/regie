//! La corbeille des essais : un dossier, où chaque fichier arrive sous un nom encore libre.
use regie_commandes::{Corbeille, PanneCorbeille};
use std::path::PathBuf;

pub fn vers(dossier: PathBuf) -> Corbeille {
    Box::new(move |fichier| {
        let nom = fichier.file_name().ok_or(PanneCorbeille::Refusee)?.to_string_lossy();
        std::fs::create_dir_all(&dossier).map_err(|_| PanneCorbeille::Absente)?;
        let libre = (1..1000).map(|i| dossier.join(if i == 1 { nom.to_string() } else { format!("{i} {nom}") })).find(|p| p.symlink_metadata().is_err());
        std::fs::rename(fichier, libre.ok_or(PanneCorbeille::Refusee)?).map_err(|_| PanneCorbeille::Refusee)
    })
}
