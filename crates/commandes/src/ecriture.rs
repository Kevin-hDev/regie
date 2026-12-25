//! La seule façon d'écrire : à côté, `sync_all`, renommage. À tout instant le fichier est entier.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

fn pas() -> io::Result<()> {
    #[cfg(test)]
    coupure::passer()?;
    Ok(())
}

pub(crate) fn ecrire(chemin: &Path, contenu: &[u8]) -> io::Result<()> {
    poser(chemin, contenu, File::sync_all).map(drop)
}

/// Pour un lot dont le contenu est déjà noté ailleurs. Rien n'est sûr avant `sync_all` sur le dernier fichier rendu.
pub(crate) fn ecrire_du_lot(chemin: &Path, contenu: &[u8]) -> io::Result<File> {
    poser(chemin, contenu, remettre_au_disque)
}

/// Le contenu part vers le disque avant le renommage, sans attendre que le disque vide son cache.
#[cfg(target_os = "macos")]
fn remettre_au_disque(fichier: &File) -> io::Result<()> {
    Ok(rustix::fs::fsync(fichier)?)
}

#[cfg(not(target_os = "macos"))]
fn remettre_au_disque(fichier: &File) -> io::Result<()> {
    fichier.sync_all()
}

fn poser(chemin: &Path, contenu: &[u8], synchroniser: fn(&File) -> io::Result<()>) -> io::Result<File> {
    let dossier = chemin.parent().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(dossier)?;
    // Le point en tête : une copie laissée par une coupure n'est jamais prise pour un vrai fichier.
    let a_cote = dossier.join(format!(".{}.regie-tmp", uuid::Uuid::new_v4().simple()));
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
        if let Err(reste) = fs::remove_file(&a_cote) {
            eprintln!("copie temporaire non retirée : {:?}", reste.kind());
        }
    }
    resultat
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
            Some(0) => Err(std::io::Error::other("coupure d'essai")),
            Some(n) => {
                RESTE.set(Some(n - 1));
                Ok(())
            }
            None => Ok(()),
        }
    }
}
