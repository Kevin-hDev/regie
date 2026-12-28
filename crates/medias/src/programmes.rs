//! Où sont les programmes dont Régie se sert, pour la fenêtre et pour le banc.
use std::env;
use std::path::{Path, PathBuf};

/// `curl` vient avec le système, toujours à la même place : ailleurs, ce serait celui d'un autre.
pub fn curl() -> Option<PathBuf> {
    #[cfg(windows)]
    let place = PathBuf::from(env::var_os("SystemRoot")?).join(r"System32\curl.exe");
    #[cfg(not(windows))]
    let place = PathBuf::from("/usr/bin/curl");
    place.is_file().then_some(place)
}

/// Un programme livré avec Régie : à côté de l'exécutable. En développement, là où l'ordinateur l'a.
pub fn trouver(nom: &str) -> Option<PathBuf> {
    let voisin = env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from));
    premier(nom, voisin.into_iter().chain(ailleurs()))
}

/// Un programme installé par l'utilisateur. Celui qu'un autre compte de l'ordinateur pourrait changer est passé.
pub fn trouver_installe(nom: &str) -> Option<PathBuf> {
    installe(nom, ailleurs())
}

fn installe(nom: &str, dossiers: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    premier(nom, dossiers.filter(|dossier| a_l_abri(&dossier.join(fichier(nom)))))
}

/// Le `PATH`, puis là où les installateurs les posent : une appli lancée par le Finder n'a presque pas de `PATH`.
fn ailleurs() -> impl Iterator<Item = PathBuf> {
    let chemins = env::var_os("PATH").map(|p| env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default();
    let habituels = ["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from);
    let le_sien = env::home_dir().map(|maison| maison.join(".local/bin"));
    chemins.into_iter().chain(le_sien).chain(habituels)
}

fn premier(nom: &str, dossiers: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    // Un dossier relatif du PATH dépendrait de l'endroit d'où l'appli est lancée.
    dossiers.filter(|d| d.is_absolute()).map(|d| d.join(fichier(nom))).find(|c| c.is_file())
}

fn fichier(nom: &str) -> String {
    format!("{nom}{}", env::consts::EXE_SUFFIX)
}

/// Faux quand un autre compte de l'ordinateur, sauf l'administrateur, peut changer ce programme ou un des dossiers qui y mènent.
#[cfg(unix)]
fn a_l_abri(programme: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    const ADMINISTRATEURS: [u32; 2] = [0, 80];
    let moi = rustix::process::getuid().as_raw();
    let tenu = |place: &Path| {
        place.metadata().is_ok_and(|infos| {
            let (mode, a_nous) = (infos.mode(), [0, moi].contains(&infos.uid()));
            // Dans un dossier comme `/tmp`, chacun ne touche qu'à ce qui est à lui.
            let chacun_le_sien = infos.is_dir() && mode & 0o1000 != 0;
            a_nous && (chacun_le_sien || mode & 0o002 == 0 && (mode & 0o020 == 0 || ADMINISTRATEURS.contains(&infos.gid())))
        })
    };
    dunce::canonicalize(programme).is_ok_and(|vrai| [programme, &vrai].iter().all(|chemin| chemin.ancestors().all(tenu)))
}

/// Windows ne laisse aux autres comptes ni le dossier de l'utilisateur ni ceux des programmes ; partout ailleurs, `C:\outils` compris, un
/// compte ordinaire peut écrire.
#[cfg(windows)]
fn a_l_abri(programme: &Path) -> bool {
    let tenus = ["ProgramFiles", "ProgramFiles(x86)", "SystemRoot"].into_iter().filter_map(env::var_os).map(PathBuf::from).chain(env::home_dir());
    let tenus: Vec<PathBuf> = tenus.filter_map(|dossier| dunce::canonicalize(dossier).ok()).collect();
    dunce::canonicalize(programme).is_ok_and(|vrai| tenus.iter().any(|dossier| vrai.starts_with(dossier)))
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

    #[test]
    fn curl_est_celui_du_systeme() {
        let voulu = std::env::var_os("SystemRoot").map_or_else(|| "/usr/bin/curl".into(), |racine| std::path::PathBuf::from(racine).join(r"System32\curl.exe"));
        assert_eq!(super::curl(), Some(voulu));
    }

    #[cfg(unix)]
    #[test]
    fn un_programme_qu_un_autre_compte_peut_changer_ne_sert_pas() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let racine = tempfile::tempdir().unwrap();
        let (dossier, lien) = (racine.path().join("outils"), racine.path().join("lien"));
        let programme = dossier.join("outil");
        std::fs::create_dir(&dossier).unwrap();
        std::fs::write(&programme, "").unwrap();
        symlink(&programme, &lien).unwrap();
        let droits = |chemin: &std::path::Path, mode| std::fs::set_permissions(chemin, std::fs::Permissions::from_mode(mode)).unwrap();
        for (du_dossier, du_programme, sert) in [(0o755, 0o755, true), (0o777, 0o755, false), (0o755, 0o777, false), (0o1777, 0o755, true)] {
            droits(&dossier, du_dossier);
            droits(&programme, du_programme);
            assert_eq!(super::a_l_abri(&programme), sert, "{du_dossier:o} {du_programme:o}");
            assert_eq!(super::a_l_abri(&lien), sert, "par un lien : {du_dossier:o} {du_programme:o}");
            assert_eq!(super::installe("outil", [dossier.clone()].into_iter()).is_some(), sert, "trouvé : {du_dossier:o} {du_programme:o}");
        }
    }
}
