//! Ce qu'un fichier réécrit garde de l'ancien : ses droits, sa liste d'accès, sa date de création et, sur Mac, ses étiquettes.
//! Le contenu passe avant : une date ou une étiquette qui ne suit pas se lit dans le journal, sans empêcher d'enregistrer.
#[cfg(any(target_os = "macos", windows))]
mod acces;
#[cfg(any(target_os = "macos", windows))]
use crate::erreurs::{pas_sur_ce_disque, remettre};
use std::fs::{self, File};
use std::io;
use std::path::Path;

pub(crate) fn recopier(ancien: &Path, neuf: &File) -> io::Result<()> {
    // Absent : un premier enregistrement n'a rien à garder.
    let Ok(infos) = fs::metadata(ancien) else { return Ok(()) };
    #[cfg(target_os = "macos")]
    if let Err(panne) = etiquettes(ancien, neuf) {
        remettre(panne.kind());
    }
    #[cfg(any(target_os = "macos", windows))]
    if let Err(panne) = dater(&infos, neuf) {
        remettre(panne.kind());
    }
    #[cfg(any(target_os = "macos", windows))]
    match File::open(ancien).and_then(|ancien| acces::recopier(&ancien, neuf)) {
        // Ce disque n'en garde pas : rien n'est perdu.
        Err(panne) if !pas_sur_ce_disque(&panne) => remettre(panne.kind()),
        _ => {}
    }
    // En dernier : une fois le fichier en lecture seule, le Mac refuse d'y ajouter une étiquette.
    neuf.set_permissions(infos.permissions())
}

#[cfg(any(target_os = "macos", windows))]
fn dater(infos: &fs::Metadata, neuf: &File) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    use std::os::macos::fs::FileTimesExt;
    #[cfg(windows)]
    use std::os::windows::fs::FileTimesExt;
    neuf.set_times(fs::FileTimes::new().set_created(infos.created()?))
}

/// Les attributs étendus : couleurs et commentaires du Finder, codage noté par TextEdit…
#[cfg(target_os = "macos")]
fn etiquettes(ancien: &Path, neuf: &File) -> io::Result<()> {
    use rustix::fs::{fsetxattr, getxattr, listxattr, XattrFlags};
    use rustix::io::Errno;
    const NOMS_OCTETS: usize = 64 * 1024;
    const VALEUR_OCTETS: usize = 1024 * 1024;
    let mut noms = vec![0; NOMS_OCTETS];
    let longueur = match listxattr(ancien, &mut noms).map_err(io::Error::from) {
        // Ce disque n'en garde pas : rien n'est perdu.
        Err(panne) if pas_sur_ce_disque(&panne) => return Ok(()),
        rendu => rendu?,
    };
    let mut valeur = vec![0; VALEUR_OCTETS];
    let mut manque = Ok(());
    for nom in noms[..longueur].split(|octet| *octet == 0).filter(|nom| !nom.is_empty()) {
        let rendu = match getxattr(ancien, nom, &mut valeur) {
            Ok(taille) if taille < VALEUR_OCTETS => fsetxattr(neuf, nom, &valeur[..taille], XattrFlags::CREATE),
            // Trop grande : le Mac le dit, ou n'en rend que le début.
            Ok(_) | Err(Errno::RANGE) => Err(Errno::FBIG),
            Err(panne) => Err(panne),
        };
        // Déjà là : le système pose lui-même les siennes sur tout fichier neuf.
        if let Err(panne) = rendu.or_else(|p| if p == Errno::EXIST { Ok(()) } else { Err(p) }) {
            manque = Err(panne.into());
        }
    }
    manque
}
