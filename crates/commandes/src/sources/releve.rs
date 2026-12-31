//! La liste des fichiers d'un dossier, sans en ouvrir aucun.
use super::nuage::dans_le_nuage;
use crate::atelier::est_un_atelier;
use crate::erreurs::disque;
use crate::reconnaitre::{compose, genre};
use regie_formats::bornes::CHEMIN_CARACTERES;
use regie_formats::{Erreur, Genre};
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use walkdir::{DirEntry, WalkDir};

pub(crate) const ENTREES_MAX: usize = 200_000;
pub(crate) const NIVEAUX_MAX: usize = 8;
/// Le dossier des fichiers qu'un montage a fait venir, à côté de sa vidéo, et le fichier posé dedans qui le fait reconnaître.
pub(crate) const MEDIAS: &str = "médias";
pub(crate) const MARQUE_MEDIAS: &str = ".regie-medias";

/// En dessous, un export est peut-être encore en train d'écrire le fichier.
const FRAIS: Duration = Duration::from_secs(3);

const PAQUETS: [&str; 16] = [
    "app", "bundle", "framework", "photoslibrary", "photolibrary", "aplibrary", "fcpbundle", "imovielibrary", "theater", "tvlibrary", "musiclibrary", "lrdata", "logicx", "band", "pkg", "rtfd",
];

/// Un chemin relatif, puis chacun des dossiers qui le contiennent, du plus proche au plus haut.
pub(crate) fn lignee(chemin: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(chemin).filter(|c| !c.is_empty()), |c| c.rsplit_once('/').map(|(dessus, _)| dessus))
}

/// Ce qui change quand un fichier change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Trace {
    pub octets: u64,
    pub modifie: SystemTime,
}

impl Trace {
    pub(crate) fn new(infos: &Metadata) -> Self {
        // Un système sans date de modification : seule la taille compte alors.
        Self { octets: infos.len(), modifie: infos.modified().unwrap_or(SystemTime::UNIX_EPOCH) }
    }

    pub(crate) fn fraiche(&self) -> bool {
        // Une date dans le futur ne dit rien : fraîche, sauf si elle est loin devant (horloge fausse).
        SystemTime::now().duration_since(self.modifie).map_or_else(|avance| avance.duration() < FRAIS, |age| age < FRAIS)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fichier {
    /// Relatif à la source, séparé par des « / », écrit comme sur le disque.
    pub chemin: String,
    pub genre: Genre,
    pub octets: u64,
    pub modifie: SystemTime,
    pub nuage: bool,
}

impl Fichier {
    fn new(chemin: String, infos: &Metadata) -> Self {
        let Trace { octets, modifie } = Trace::new(infos);
        Self { genre: genre(Path::new(&chemin)), chemin, octets, modifie, nuage: dans_le_nuage(infos) }
    }

    /// Un seul fichier, désigné par son chemin réel dans la source.
    pub(crate) fn lire(racine: &Path, reel: &Path) -> Option<Self> {
        let infos = reel.metadata().ok().filter(|m| m.is_file())?;
        Some(Self::new(relatif(racine, reel)?, &infos))
    }

    pub(crate) fn nom(&self) -> &str {
        self.chemin.rsplit('/').next().unwrap_or(&self.chemin)
    }

    pub(crate) fn souche(&self) -> &str {
        self.nom().rsplit_once('.').map_or(self.nom(), |(souche, _)| souche)
    }

    /// Une vidéo ou un son : de quoi faire une fiche.
    pub(crate) fn media(&self) -> bool {
        matches!(self.genre, Genre::Video | Genre::Son)
    }

    /// Le dossier qui le contient ; vide à la racine.
    pub(crate) fn parent(&self) -> &str {
        self.chemin.rsplit_once('/').map_or("", |(parent, _)| parent)
    }
}

#[derive(Default)]
pub(crate) struct Releve {
    /// Dans l'ordre des chemins.
    pub fichiers: Vec<Fichier>,
    /// Il en manque : trop de fichiers, trop profond, ou un sous-dossier que le système refuse d'ouvrir.
    pub tronque: bool,
}

fn cache(entree: &DirEntry) -> bool {
    if entree.file_name().to_string_lossy().starts_with('.') {
        return true;
    }
    #[cfg(windows)]
    return entree.metadata().is_ok_and(|m| std::os::windows::fs::MetadataExt::file_attributes(&m) & 0x2 != 0);
    #[cfg(not(windows))]
    false
}

/// Un dossier dont le nom suffit à dire qu'il ne contient pas les vidéos de l'utilisateur.
pub(super) fn jamais_releve(nom: &str) -> bool {
    nom == "node_modules" || nom.rsplit_once('.').is_some_and(|(_, e)| PAQUETS.iter().any(|p| p.eq_ignore_ascii_case(e)))
}

/// Les copies qu'un montage a prises : son nom seul écarterait un dossier « médias » de l'utilisateur.
fn est_a_un_montage(entree: &DirEntry) -> bool {
    entree.file_name().to_str().is_some_and(|nom| compose(nom) == MEDIAS) && entree.path().join(MARQUE_MEDIAS).is_file()
}

fn a_ecarter(entree: &DirEntry) -> bool {
    if entree.depth() == 0 {
        return false;
    }
    let dossier = entree.file_type().is_dir();
    cache(entree) || dossier && (entree.file_name().to_str().is_some_and(jamais_releve) || est_un_atelier(entree.path()) || est_a_un_montage(entree))
}

/// Relatif à `racine`, en « / ». `None` pour un nom qui n'est pas du texte, ou plus long que ce qu'une fiche sait porter :
/// le contrat ne saurait pas le nommer.
pub(crate) fn relatif(racine: &Path, chemin: &Path) -> Option<String> {
    let morceaux: Option<Vec<&str>> = chemin.strip_prefix(racine).ok()?.iter().map(|m| m.to_str()).collect();
    Some(morceaux?.join("/")).filter(|chemin| chemin.len() <= CHEMIN_CARACTERES)
}

/// `depart` est dans `racine`, ou c'est elle ; les chemins rendus sont relatifs à `racine`.
pub(crate) fn relever(racine: &Path, depart: &Path, niveaux: usize, entrees_max: usize) -> Result<Releve, Erreur> {
    let mut releve = Releve::default();
    let marche = WalkDir::new(depart).follow_links(false).max_depth(niveaux).into_iter().filter_entry(|e| !a_ecarter(e));
    for (rang, entree) in marche.enumerate() {
        if rang >= entrees_max {
            releve.tronque = true;
            break;
        }
        let entree = match entree {
            Ok(entree) => entree,
            // La racine elle-même : rien à montrer, on dit pourquoi.
            Err(panne) if panne.depth() == 0 => return Err(disque(panne.into())),
            Err(_) => {
                releve.tronque = true;
                continue;
            }
        };
        if entree.file_type().is_dir() {
            releve.tronque |= entree.depth() == niveaux && niveaux == NIVEAUX_MAX;
            continue;
        }
        if !entree.file_type().is_file() {
            continue;
        }
        let (Some(chemin), Ok(infos)) = (relatif(racine, entree.path()), entree.metadata()) else {
            releve.tronque = true;
            continue;
        };
        releve.fichiers.push(Fichier::new(chemin, &infos));
    }
    releve.fichiers.sort_by(|a, b| a.chemin.cmp(&b.chemin));
    #[cfg(test)]
    if let Some(geste) = PENDANT.take() {
        geste();
    }
    Ok(releve)
}

/// Une source entière.
pub(crate) fn relever_source(racine: &Path) -> Result<Releve, Erreur> {
    relever(racine, racine, NIVEAUX_MAX, ENTREES_MAX)
}

#[cfg(test)]
thread_local! {
    /// Ce qu'un essai fait pendant un relevé, avant que son résultat serve.
    pub(crate) static PENDANT: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn chemin_reel(racine: &Path, fichier: &Fichier) -> PathBuf {
    racine.join(&fichier.chemin)
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::fs;

    #[test]
    fn un_releve_est_borne_en_nombre_et_en_profondeur() {
        let racine = tempfile::tempdir().unwrap();
        let profond = racine.path().join("a/b/c/d/e/f/g/h");
        fs::create_dir_all(&profond).unwrap();
        fs::write(profond.parent().unwrap().join("vu.mp4"), "x").unwrap();
        fs::write(profond.join("trop-loin.mp4"), "x").unwrap();
        let releve = relever_source(racine.path()).unwrap();
        assert_eq!((releve.fichiers.len(), releve.tronque), (1, true));
        assert_eq!(releve.fichiers[0].parent(), "a/b/c/d/e/f/g");
        fs::remove_dir_all(&profond).unwrap();
        (0..20).for_each(|i| fs::write(racine.path().join(format!("{i}.mp4")), "x").unwrap());
        let coupe = relever(racine.path(), racine.path(), NIVEAUX_MAX, 10).unwrap();
        assert!(coupe.tronque && coupe.fichiers.len() < 10);
        assert!(!relever_source(racine.path()).unwrap().tronque);
    }

    #[test]
    fn un_fichier_est_frais_trois_secondes() {
        let il_y_a = |s| Trace { octets: 1, modifie: SystemTime::now() - Duration::from_secs(s) }.fraiche();
        assert!(il_y_a(1) && !il_y_a(5));
        assert!(!Trace { octets: 1, modifie: SystemTime::now() + Duration::from_secs(3600) }.fraiche());
    }

    #[test]
    fn un_chemin_trop_long_pour_une_fiche_passe_pour_innommable() {
        let racine = Path::new("/source");
        let long = |octets: usize| relatif(racine, &racine.join("a".repeat(octets))).map(|c| c.len());
        assert_eq!((long(CHEMIN_CARACTERES), long(CHEMIN_CARACTERES + 1)), (Some(CHEMIN_CARACTERES), None));
    }
}
