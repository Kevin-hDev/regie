//! Où sont les programmes dont Régie se sert, pour la fenêtre et pour le banc.
use std::env;
use std::path::PathBuf;

/// À côté de l'exécutable, puis dans le `PATH`, puis là où les installateurs les posent : une appli lancée par le Finder n'a presque pas de `PATH`.
pub fn trouver(nom: &str) -> Option<PathBuf> {
    let voisin = env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from));
    let chemins = env::var_os("PATH").map(|p| env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default();
    let habituels = ["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from);
    let le_sien = env::home_dir().map(|maison| maison.join(".local/bin"));
    premier(nom, voisin.into_iter().chain(chemins).chain(le_sien).chain(habituels))
}

fn premier(nom: &str, dossiers: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    let fichier = format!("{nom}{}", env::consts::EXE_SUFFIX);
    // Un dossier relatif du PATH dépendrait de l'endroit d'où l'appli est lancée.
    dossiers.filter(|d| d.is_absolute()).map(|d| d.join(&fichier)).find(|c| c.is_file())
}

#[cfg(test)]
mod essais {
    #[test]
    fn le_premier_dossier_qui_le_porte_gagne_et_un_dossier_relatif_est_ignore() {
        let racine = std::env::temp_dir().join(format!("regie-programmes-{}", std::process::id()));
        let (a, b) = (racine.join("a"), racine.join("b"));
        let nom = format!("outil{}", std::env::consts::EXE_SUFFIX);
        for dossier in [&a, &b] {
            std::fs::create_dir_all(dossier).unwrap();
            std::fs::write(dossier.join(&nom), "").unwrap();
        }
        let dossiers = vec!["relatif".into(), racine.join("vide"), b.clone(), a];
        assert_eq!(super::premier("outil", dossiers.into_iter()), Some(b.join(&nom)));
        assert_eq!(super::premier("absent", [b].into_iter()), None);
        std::fs::remove_dir_all(racine).unwrap();
    }
}
