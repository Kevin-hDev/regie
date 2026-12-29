//! La seule façon d'écrire : à côté, `sync_all`, renommage. À tout instant le fichier est entier.
#[cfg(unix)]
use crate::erreurs::{pas_sur_ce_disque, remettre};
use crate::identite;
use crate::reconnaitre::compose;
use std::fs::{self, File, OpenOptions};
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
    poser(chemin, contenu, jusqu_au_disque)?;
    en_place(chemin);
    Ok(())
}

/// Un dossier rempli à côté prend son nom : personne ne le voit à moitié. Sous Windows, un antivirus qui en lit un fichier l'empêche.
pub(crate) fn nommer_dossier(a_cote: &Path, chemin: &Path) -> io::Result<()> {
    pas()?;
    fs::rename(a_cote, chemin)?;
    en_place(chemin);
    Ok(())
}

/// Ce qui vient d'être renommé est entier : dire « raté » ferait recommencer, ou croire perdu, ce qui est écrit.
#[cfg_attr(not(unix), allow(unused_variables))]
fn en_place(chemin: &Path) {
    #[cfg(unix)]
    if let Err(panne) = rendre_le_nom_durable(chemin) {
        remettre(panne.kind());
    }
}

/// Le contenu est sur le disque, mais son nouveau nom vit dans le dossier : une panne de courant peut encore le perdre.
#[cfg(unix)]
fn rendre_le_nom_durable(chemin: &Path) -> io::Result<()> {
    pas()?;
    let dossier = chemin.parent().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    match jusqu_au_disque(&File::open(dossier)?) {
        // Des disques réseau ne savent pas le faire pour un dossier, et le disent de l'une de ces deux façons.
        Err(panne) if !pas_sur_ce_disque(&panne) && panne.kind() != io::ErrorKind::InvalidInput => Err(panne),
        _ => Ok(()),
    }
}

/// Pour un lot dont le contenu est déjà noté ailleurs. Rien n'est sûr avant `sync_all` sur le dernier fichier rendu.
pub(crate) fn ecrire_du_lot(chemin: &Path, contenu: &[u8]) -> io::Result<File> {
    poser(chemin, contenu, remettre_au_disque)
}

/// L'ancien part d'abord : ses droits passeraient au nouveau.
pub(crate) fn ecrire_secret(chemin: &Path, contenu: &[u8]) -> io::Result<()> {
    effacer(chemin)?;
    ecrire(chemin, contenu)
}

/// Attend que le disque vide son cache. Sauf dans les essais : aucun ne coupe le courant, et la suite y passerait une minute de plus.
/// Ceux de `charge`, optimisés, attendent vraiment : ils mesurent ce que l'utilisateur attend.
pub(crate) fn jusqu_au_disque(fichier: &File) -> io::Result<()> {
    if cfg!(all(test, debug_assertions)) { remettre_au_disque(fichier) } else { fichier.sync_all() }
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

/// Pour créer un fichier que l'utilisateur est seul à lire, dès sa naissance : il porte peut-être le texte d'un fichier privé.
/// `identite::recopier` lui rend ensuite les droits de celui qu'il remplace.
pub(crate) fn prive() -> OpenOptions {
    let mut options = File::options();
    options.read(true).write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    // Lire, écrire, et changer la liste d'accès, ce que Windows ne permet pas de lui-même.
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::access_mode(&mut options, 0x8000_0000 | 0x4000_0000 | 0x0004_0000);
    options
}

fn poser(chemin: &Path, contenu: &[u8], synchroniser: fn(&File) -> io::Result<()>) -> io::Result<File> {
    let dossier = chemin.parent().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(dossier)?;
    // Le point en tête : une copie laissée par une coupure n'est jamais prise pour un vrai fichier.
    let a_cote = nom_a_cote(dossier);
    let resultat = (|| {
        let mut fichier = prive().create_new(true).open(&a_cote)?;
        if let Err(panne) = pas() {
            fichier.write_all(&contenu[..contenu.len() / 2])?;
            return Err(panne);
        }
        fichier.write_all(contenu)?;
        identite::recopier(chemin, &fichier)?;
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

/// Un dossier à Régie, que seul un travail en cours remplit : ce travail fini, ou Régie rouverte, il ne porte plus que des restes.
pub(crate) fn vider_les_provisoires(dossier: &Path) {
    match fs::remove_dir_all(dossier) {
        Err(panne) if panne.kind() != io::ErrorKind::NotFound => eprintln!("provisoires non rangés : {:?}", panne.kind()),
        _ => {}
    }
}

/// Un fichier déjà absent n'est pas une panne.
pub(crate) fn effacer(chemin: &Path) -> io::Result<()> {
    pas()?;
    retirer(chemin, |c| fs::remove_file(c))
}

/// Vide, sinon c'est une panne.
pub(crate) fn effacer_dossier(chemin: &Path) -> io::Result<()> {
    retirer(chemin, |c| fs::remove_dir(c))
}

/// Sur un disque exFAT, le Mac montre les accents décomposés, et dit « absent » quand on efface sous cette forme un nom composé
/// qu'il vient pourtant de lire.
fn retirer(chemin: &Path, geste: impl Fn(&Path) -> io::Result<()>) -> io::Result<()> {
    let absent = |panne: &io::Error| panne.kind() == io::ErrorKind::NotFound;
    match geste(chemin) {
        Err(panne) if absent(&panne) => {}
        rendu => return rendu,
    }
    if chemin.symlink_metadata().is_err_and(|panne| absent(&panne)) {
        return Ok(());
    }
    let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
    geste(&chemin.with_file_name(compose(&nom).as_ref())).map_err(|panne| if absent(&panne) { io::Error::other("toujours là") } else { panne })
}

#[cfg(all(test, target_os = "macos"))]
mod essais {
    use super::*;

    #[test]
    fn un_nom_que_le_disque_ne_reconnait_que_compose_s_efface_quand_meme() {
        let dossier = tempfile::tempdir().unwrap();
        let comme_exfat = |c: &Path| if c.ends_with("l\u{e9}gende") { fs::remove_file(c) } else { Err(io::ErrorKind::NotFound.into()) };
        let (compose, decompose) = (dossier.path().join("l\u{e9}gende"), dossier.path().join("le\u{301}gende"));
        fs::write(&compose, "texte").unwrap();
        retirer(&decompose, comme_exfat).unwrap();
        assert!(!compose.exists());
        // Absent pour de bon : rien à dire. Toujours là : jamais passé pour effacé.
        retirer(&decompose, comme_exfat).unwrap();
        fs::write(dossier.path().join("autre"), "texte").unwrap();
        assert!(retirer(&dossier.path().join("autre"), comme_exfat).is_err());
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
