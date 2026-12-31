//! Les provisoires d'une copie hors des dossiers de Régie : chacun est noté avant d'être écrit, un fichier par provisoire.
//! Appli tuée ou disque retiré, l'ouverture suivante le retrouve ; `vider_les_provisoires` ne voit que les dossiers de Régie.
use crate::ecriture::{ecrire, est_temporaire};
use crate::fabriques::EnCours;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

/// Au-delà, les plus anciennes notes sont oubliées : des disques qu'on ne rebranche plus.
const NOTES_MAX: usize = 100;
const NOTE_OCTETS_MAX: u64 = 16 * 1024;

#[derive(Serialize, Deserialize)]
struct Note {
    version: u32,
    chemin: PathBuf,
}

fn notes(donnees: &Path) -> PathBuf {
    donnees.join("copies-en-cours")
}

/// Un provisoire noté. L'ordre des champs compte : le fichier part d'abord, puis sa note.
pub(super) struct Provisoire {
    en_cours: EnCours,
    _marque: Marque,
}

impl Provisoire {
    pub(super) fn nouveau(donnees: &Path, dossier: &Path) -> io::Result<Self> {
        let en_cours = EnCours::nouveau(dossier)?;
        let note = notes(donnees).join(uuid::Uuid::new_v4().simple().to_string());
        fs::create_dir_all(notes(donnees))?;
        ecrire(&note, &serde_json::to_vec(&Note { version: 1, chemin: en_cours.chemin().to_owned() })?)?;
        let _marque = Marque { note, provisoire: en_cours.chemin().to_owned() };
        Ok(Self { en_cours, _marque })
    }

    pub(super) fn chemin(&self) -> &Path {
        self.en_cours.chemin()
    }
}

struct Marque {
    note: PathBuf,
    provisoire: PathBuf,
}

impl Drop for Marque {
    fn drop(&mut self) {
        oublier_si_parti(&self.note, &self.provisoire);
    }
}

/// La note reste tant qu'on ne peut pas dire que le fichier est parti : son dossier absent, il est peut-être sur la clé.
fn oublier_si_parti(note: &Path, provisoire: &Path) {
    let parti = matches!(provisoire.symlink_metadata(), Err(panne) if panne.kind() == io::ErrorKind::NotFound);
    if parti && provisoire.parent().is_some_and(Path::is_dir) {
        // Une note qui reste sera relue à l'ouverture.
        let _ = fs::remove_file(note);
    }
}

/// À l'ouverture. Les notes, locales, se listent ici ; les fichiers qu'elles nomment, peut-être sur un disque réseau absent,
/// s'effacent dans un fil à part que rien n'attend. Un provisoire noté ensuite n'est pas dans la liste.
pub(crate) fn nettoyer(donnees: &Path) -> Option<JoinHandle<()>> {
    let listees = lister(donnees);
    if listees.is_empty() {
        return None;
    }
    match std::thread::Builder::new().name("restes".into()).spawn(move || effacer(listees)) {
        Ok(fil) => Some(fil),
        Err(panne) => {
            eprintln!("restes de copie non effacés : {:?}", panne.kind());
            None
        }
    }
}

/// Chaque note, avec le provisoire qu'elle nomme. Les notes abîmées ou en trop partent.
fn lister(donnees: &Path) -> Vec<(PathBuf, PathBuf)> {
    let Ok(lues) = fs::read_dir(notes(donnees)) else { return Vec::new() };
    let mut lues: Vec<_> = lues.flatten().map(|e| (e.metadata().and_then(|m| m.modified()).ok(), e.path())).collect();
    lues.sort_by_key(|(quand, _)| std::cmp::Reverse(*quand));
    let mut listees = Vec::new();
    for (rang, (_, note)) in lues.into_iter().enumerate() {
        let mut octets = Vec::new();
        let lue = fs::File::open(&note).and_then(|f| f.take(NOTE_OCTETS_MAX).read_to_end(&mut octets));
        let provisoire = lue.ok().and_then(|_| serde_json::from_slice::<Note>(&octets).ok()).map(|n| n.chemin);
        // Seul un fichier au nom de provisoire de Régie s'efface, quoi que dise la note.
        match provisoire.filter(|p| p.file_name().is_some_and(|nom| est_temporaire(&nom.to_string_lossy()))) {
            Some(provisoire) if rang < NOTES_MAX => listees.push((note, provisoire)),
            _ => {
                let _ = fs::remove_file(&note);
            }
        }
    }
    listees
}

fn effacer(listees: Vec<(PathBuf, PathBuf)>) {
    for (note, provisoire) in listees {
        if let Err(panne) = fs::remove_file(&provisoire) {
            if panne.kind() != io::ErrorKind::NotFound {
                eprintln!("reste de copie non effacé : {:?}", panne.kind());
            }
        }
        oublier_si_parti(&note, &provisoire);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Ce que la copie note, l'ouverture le retrouve : ici, comme coupée avant tout rangement.
    #[test]
    fn un_provisoire_abandonne_se_retrouve_par_sa_note() {
        let (donnees, choisi) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let provisoire = Provisoire::nouveau(donnees.path(), choisi.path()).unwrap();
        fs::write(provisoire.chemin(), "moitié").unwrap();
        std::mem::forget(provisoire);
        nettoyer(donnees.path()).unwrap().join().unwrap();
        assert_eq!(fs::read_dir(choisi.path()).unwrap().count(), 0);
        assert_eq!(fs::read_dir(notes(donnees.path())).unwrap().count(), 0);
    }

    #[test]
    fn un_provisoire_note_apres_l_ouverture_reste() {
        let (donnees, choisi) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let listees = lister(donnees.path());
        let provisoire = Provisoire::nouveau(donnees.path(), choisi.path()).unwrap();
        fs::write(provisoire.chemin(), "en cours").unwrap();
        effacer(listees);
        assert!(provisoire.chemin().is_file());
    }

    #[test]
    fn un_provisoire_lache_ne_laisse_pas_de_note() {
        let (donnees, choisi) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        drop(Provisoire::nouveau(donnees.path(), choisi.path()).unwrap());
        assert_eq!(fs::read_dir(notes(donnees.path())).unwrap().count(), 0);
    }
}
