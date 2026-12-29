//! Ce que Régie fabrique et peut refaire : affiches et copies de lecture. L'effacer à la main ne casse rien.
//! La date de modification d'un fichier du cache est celle de son dernier usage.
use crate::ecriture::{effacer_les_restes, est_temporaire, nom_a_cote, remettre_au_disque, retirer_temporaire};
use crate::reperes::empreinte;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

pub(crate) const HEURE: Duration = Duration::from_secs(3600);
/// Les copies d'un montage : la page redemande leurs adresses sans cesse, celles d'un montage ouvert ont donc toujours servi du jour.
pub(crate) const COPIES_GARDEES: Duration = Duration::from_secs(24 * 3600);
pub(crate) const COPIES_OCTETS: u64 = 20 * 1024 * 1024 * 1024;
/// Noter chaque usage écrirait sans arrêt ; à dix minutes près suffit pour savoir ce qui est ancien.
const DATE_VIEILLE: Duration = Duration::from_secs(600);
/// Le ménage relit tout le dossier : après chaque affiche, il coûterait plus que l'affiche.
const ENTRE_DEUX_MENAGES: u64 = 100 * 1024 * 1024;

pub(crate) struct Cache {
    pub dossier: PathBuf,
    borne: AtomicU64,
    /// Ce qui a servi depuis moins longtemps n'est pas retiré pour faire de la place.
    protege: Duration,
    depuis_le_menage: AtomicU64,
}

/// L'empreinte de ce dont dépend un fichier fabriqué : la recette et sa version, puis le fichier de départ.
pub(crate) fn cle(recette: &str, chemin: &Path, octets: u64, modifie: SystemTime) -> String {
    let date = modifie.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    empreinte(format!("{recette}\0{octets}\0{date}\0{}", chemin.display()).as_bytes())
}

fn age(date: io::Result<SystemTime>) -> Duration {
    date.ok().and_then(|d| SystemTime::now().duration_since(d).ok()).unwrap_or_default()
}

impl Cache {
    pub(crate) fn new(dossier: PathBuf, borne: u64, protege: Duration) -> Self {
        Self { dossier, borne: AtomicU64::new(borne), protege, depuis_le_menage: AtomicU64::new(0) }
    }

    /// Une autre place, tenue tout de suite.
    pub(crate) fn borner(&self, octets: u64) {
        self.borne.store(octets, Ordering::Relaxed);
        self.menage();
    }

    fn place(&self, cle: &str, extension: &str) -> PathBuf {
        self.dossier.join(format!("{cle}.{extension}"))
    }

    pub(crate) fn trouver(&self, cle: &str, extension: &str) -> Option<PathBuf> {
        Some(self.place(cle, extension)).filter(|p| p.is_file())
    }

    /// Un fichier qu'on sert : il ne sera pas le premier retiré. Sans effet hors du cache.
    pub(crate) fn servi(&self, chemin: &Path) {
        if chemin.parent() != Some(&self.dossier) || !fs::metadata(chemin).is_ok_and(|m| age(m.modified()) > DATE_VIEILLE) {
            return;
        }
        if let Err(panne) = File::options().write(true).open(chemin).and_then(|f| f.set_modified(SystemTime::now())) {
            eprintln!("date du cache non notée : {:?}", panne.kind());
        }
    }

    /// `faire` écrit à l'emplacement qu'on lui donne ; rien n'apparaît sous son nom final avant d'être entier.
    pub(crate) fn fabriquer<E: From<io::Error>>(&self, cle: &str, extension: &str, faire: impl FnOnce(&Path) -> Result<(), E>) -> Result<PathBuf, E> {
        fs::create_dir_all(&self.dossier)?;
        let (a_cote, place) = (nom_a_cote(&self.dossier), self.place(cle, extension));
        let resultat = faire(&a_cote).and_then(|()| Ok(self.poser(&a_cote, &place)?));
        if resultat.is_err() {
            retirer_temporaire(&a_cote);
        }
        let octets = resultat?;
        if self.depuis_le_menage.fetch_add(octets, Ordering::Relaxed) + octets > ENTRE_DEUX_MENAGES {
            self.menage();
        }
        Ok(place)
    }

    fn poser(&self, a_cote: &Path, place: &Path) -> io::Result<u64> {
        let fichier = File::options().read(true).write(true).open(a_cote)?;
        remettre_au_disque(&fichier)?;
        let octets = fichier.metadata()?.len();
        fs::rename(a_cote, place)?;
        Ok(octets)
    }

    /// Ramène le cache sous sa borne, en commençant par ce qui n'a pas servi depuis le plus longtemps.
    pub(crate) fn menage(&self) {
        self.depuis_le_menage.store(0, Ordering::Relaxed);
        if let Err(panne) = self.ranger(self.borne.load(Ordering::Relaxed), self.protege) {
            if panne.kind() != io::ErrorKind::NotFound {
                eprintln!("cache non rangé : {:?}", panne.kind());
            }
        }
    }

    /// Tout ce qui peut partir : ce qui a servi dans l'heure est peut-être en train d'être lu, et reste.
    pub(crate) fn vider(&self) -> io::Result<()> {
        match self.ranger(0, HEURE) {
            Err(panne) if panne.kind() != io::ErrorKind::NotFound => Err(panne),
            _ => Ok(()),
        }
    }

    fn ranger(&self, borne: u64, protege: Duration) -> io::Result<()> {
        effacer_les_restes(&self.dossier)?;
        let (mut total, mut anciens) = (0, Vec::new());
        for entree in fs::read_dir(&self.dossier)? {
            let entree = entree?;
            // Un temporaire renommé entre-temps : il sera compté au prochain ménage.
            let Ok(infos) = entree.metadata() else { continue };
            let (nom, age) = (entree.file_name(), age(infos.modified()));
            if est_temporaire(&nom.to_string_lossy()) {
                continue;
            }
            total += infos.len();
            if age > protege {
                anciens.push((age, infos.len(), entree.path()));
            }
        }
        anciens.sort();
        while total > borne {
            let Some((_, octets, chemin)) = anciens.pop() else { break };
            match fs::remove_file(chemin) {
                Ok(()) => total -= octets,
                // Tenu ouvert par un lecteur (Windows) : on passe au suivant.
                Err(panne) => eprintln!("fichier du cache non retiré : {:?}", panne.kind()),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn poser(cache: &Cache, nom: &str, octets: usize, heures: u64) {
        fs::create_dir_all(&cache.dossier).unwrap();
        let fichier = File::create(cache.dossier.join(nom)).unwrap();
        fichier.set_len(octets as u64).unwrap();
        fichier.set_modified(SystemTime::now() - HEURE * heures as u32).unwrap();
    }

    #[test]
    fn le_plus_anciennement_utilise_part_d_abord_jamais_ce_qui_sert_ou_se_fabrique() {
        let racine = tempfile::tempdir().unwrap();
        let cache = Cache::new(racine.path().join("cache"), 250, HEURE);
        for (nom, heures) in [("vieux.mp4", 30), ("moyen.jpg", 20), ("recent.mp4", 0), (".a.regie-tmp", 2), (".b.regie-tmp", 30)] {
            poser(&cache, nom, 100, heures);
        }
        cache.menage();
        let reste = |nom: &str| cache.dossier.join(nom).exists();
        assert_eq!(["vieux.mp4", "moyen.jpg", "recent.mp4", ".a.regie-tmp", ".b.regie-tmp"].map(reste), [false, true, true, true, false]);
        // Servi, l'ancien redevient récent : rien ne part plus, même si la borne est dépassée.
        poser(&cache, "gros.mp4", 200, 40);
        cache.servi(&cache.dossier.join("gros.mp4"));
        cache.servi(&cache.dossier.join("moyen.jpg"));
        cache.menage();
        assert!(reste("gros.mp4") && reste("moyen.jpg"));
    }

    #[test]
    fn une_protection_d_un_jour_tient_devant_la_borne_mais_pas_devant_vider() {
        let racine = tempfile::tempdir().unwrap();
        let cache = Cache::new(racine.path().join("copies"), 0, COPIES_GARDEES);
        poser(&cache, "hier.mp4", 100, 30);
        poser(&cache, "tantot.mp4", 100, 5);
        cache.menage();
        assert_eq!(["hier.mp4", "tantot.mp4"].map(|n| cache.dossier.join(n).exists()), [false, true]);
        cache.vider().unwrap();
        assert!(!cache.dossier.join("tantot.mp4").exists());
    }

    #[test]
    fn une_fabrication_ratee_ne_laisse_rien() {
        let racine = tempfile::tempdir().unwrap();
        let cache = Cache::new(racine.path().join("cache"), 250, HEURE);
        let rate = cache.fabriquer("a", "jpg", |p| fs::write(p, "moitié").and(Err(io::Error::other("raté"))));
        assert!(rate.is_err() && cache.trouver("a", "jpg").is_none());
        assert_eq!(fs::read_dir(&cache.dossier).unwrap().count(), 0);
        assert!(cache.fabriquer("a", "jpg", |p| fs::write(p, "entier")).unwrap().ends_with("a.jpg"));
        assert!(cache.trouver("a", "jpg").is_some());
    }

    #[test]
    fn la_cle_change_avec_le_fichier_et_la_recette() {
        let base = cle("affiche 1", Path::new("/a"), 1, SystemTime::UNIX_EPOCH);
        for autre in [cle("affiche 2", Path::new("/a"), 1, SystemTime::UNIX_EPOCH), cle("affiche 1", Path::new("/b"), 1, SystemTime::UNIX_EPOCH), cle("affiche 1", Path::new("/a"), 2, SystemTime::UNIX_EPOCH), cle("affiche 1", Path::new("/a"), 1, SystemTime::now())] {
            assert_ne!(base, autre);
        }
    }
}
