//! La seule façon d'écrire : à côté, `sync_all`, renommage. À tout instant le fichier est entier.
#[cfg(unix)]
use crate::erreurs::pas_sur_ce_disque;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Un pas durable : là où une coupure peut tomber.
pub(crate) fn pas() -> io::Result<()> {
    #[cfg(test)]
    coupure::passer()?;
    Ok(())
}

pub(crate) fn ecrire(chemin: &Path, contenu: &[u8]) -> io::Result<()> {
    poser(chemin, contenu, File::sync_all)?;
    #[cfg(unix)]
    rendre_le_nom_durable(chemin)?;
    Ok(())
}

/// Le contenu est sur le disque, mais son nouveau nom vit dans le dossier : une panne de courant peut encore le perdre.
#[cfg(unix)]
fn rendre_le_nom_durable(chemin: &Path) -> io::Result<()> {
    pas()?;
    let dossier = chemin.parent().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    match File::open(dossier)?.sync_all() {
        // Des disques réseau ne savent pas le faire pour un dossier, et le disent de l'une de ces deux façons.
        Err(panne) if !pas_sur_ce_disque(&panne) && panne.kind() != io::ErrorKind::InvalidInput => Err(panne),
        _ => Ok(()),
    }
}

/// Pour un lot dont le contenu est déjà noté ailleurs. Rien n'est sûr avant `sync_all` sur le dernier fichier rendu.
pub(crate) fn ecrire_du_lot(chemin: &Path, contenu: &[u8]) -> io::Result<File> {
    poser(chemin, contenu, remettre_au_disque)
}

/// Le contenu part vers le disque avant le renommage, sans attendre que le disque vide son cache.
#[cfg(target_os = "macos")]
pub(crate) fn remettre_au_disque(fichier: &File) -> io::Result<()> {
    Ok(rustix::fs::fsync(fichier)?)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn remettre_au_disque(fichier: &File) -> io::Result<()> {
    fichier.sync_all()
}

const TEMPORAIRE: &str = ".regie-tmp";
const ABANDONNE: Duration = Duration::from_secs(24 * 3600);

/// Un nom caché dans le même dossier, à renommer une fois le fichier entier.
pub(crate) fn nom_a_cote(dossier: &Path) -> PathBuf {
    dossier.join(format!(".{}{TEMPORAIRE}", uuid::Uuid::new_v4().simple()))
}

pub(crate) fn est_temporaire(nom: &str) -> bool {
    nom.starts_with('.') && nom.ends_with(TEMPORAIRE)
}

fn poser(chemin: &Path, contenu: &[u8], synchroniser: fn(&File) -> io::Result<()>) -> io::Result<File> {
    let dossier = chemin.parent().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(dossier)?;
    // Le point en tête : une copie laissée par une coupure n'est jamais prise pour un vrai fichier.
    let a_cote = nom_a_cote(dossier);
    let resultat = (|| {
        let mut fichier = File::create_new(&a_cote)?;
        if let Err(panne) = pas() {
            fichier.write_all(&contenu[..contenu.len() / 2])?;
            return Err(panne);
        }
        fichier.write_all(contenu)?;
        if let Ok(ancien) = fs::metadata(chemin) {
            fichier.set_permissions(ancien.permissions())?;
        }
        synchroniser(&fichier)?;
        pas()?;
        fs::rename(&a_cote, chemin)?;
        Ok(fichier)
    })();
    if resultat.is_err() {
        retirer_temporaire(&a_cote);
    }
    resultat
}

/// Caché et sans effet : s'il ne part pas, ce n'est pas une panne à montrer.
pub(crate) fn retirer_temporaire(a_cote: &Path) {
    match fs::remove_file(a_cote) {
        Err(reste) if reste.kind() != io::ErrorKind::NotFound => eprintln!("copie temporaire non retirée : {:?}", reste.kind()),
        _ => {}
    }
}

/// Les restes d'une coupure ou d'un arrêt brutal. Un jour : plus personne ne peut être en train de les écrire.
pub(crate) fn effacer_les_restes(dossier: &Path) -> io::Result<()> {
    for entree in fs::read_dir(dossier)? {
        let entree = entree?;
        let age = entree.metadata().and_then(|m| m.modified()).ok().and_then(|d| d.elapsed().ok()).unwrap_or_default();
        if est_temporaire(&entree.file_name().to_string_lossy()) && age > ABANDONNE {
            retirer_temporaire(&entree.path());
        }
    }
    Ok(())
}

/// Un fichier déjà absent n'est pas une panne.
pub(crate) fn effacer(chemin: &Path) -> io::Result<()> {
    pas()?;
    match fs::remove_file(chemin) {
        Err(panne) if panne.kind() != io::ErrorKind::NotFound => Err(panne),
        _ => Ok(()),
    }
}

/// La panne des essais : après `n` pas durables, plus rien ne s'écrit, comme si l'appli était morte.
#[cfg(test)]
pub(crate) mod coupure {
    use std::cell::Cell;
    thread_local! { static RESTE: Cell<Option<u32>> = const { Cell::new(None) }; }

    pub(crate) fn apres(pas: Option<u32>) {
        RESTE.set(pas);
    }

    pub(super) fn passer() -> std::io::Result<()> {
        match RESTE.get() {
            Some(0) => Err(std::io::Error::new(std::io::ErrorKind::StorageFull, "coupure d'essai")),
            Some(n) => {
                RESTE.set(Some(n - 1));
                Ok(())
            }
            None => Ok(()),
        }
    }
}
