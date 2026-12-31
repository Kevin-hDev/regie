//! Les fichiers qu'un export est peut-être encore en train d'écrire : regardés à nouveau, de plus en plus rarement.
use crate::sources::Trace;
use regie_formats::Id;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

const REGARDS_MAX: usize = 5_000;
const ESSAIS_MAX: u32 = 20;
const PREMIER: Duration = Duration::from_millis(if cfg!(test) { 50 } else { 1_000 });
const PLUS_LONG: Duration = Duration::from_secs(60);
/// Un export peut faire une pause : au-delà, un fichier illisible l'est pour de bon.
const ENCORE_POSSIBLE: Duration = Duration::from_secs(600);

struct Regard {
    trace: Trace,
    essais: u32,
    /// `None` : il est dans la file des mesures.
    prochain: Option<Instant>,
    en_ecriture: bool,
    videos: BTreeSet<Option<Id>>,
}

#[derive(Default)]
pub(super) struct Regards(HashMap<PathBuf, Regard>);

#[derive(Debug, PartialEq)]
pub(super) enum Verdict {
    /// Ce qui a été mesuré vaut pour ce fichier. `encore` : illisible, mais assez récent pour qu'on y revienne.
    Garder { encore: bool },
    Revoir { en_ecriture: bool },
}

/// `avant` et `apres` la mesure ; `deja` : au regard précédent.
pub(super) fn juger(avant: Trace, apres: Trace, deja: Option<Trace>, lisible: bool) -> Verdict {
    if avant != apres {
        return Verdict::Revoir { en_ecriture: true };
    }
    let stable = !apres.fraiche() || lisible && deja == Some(apres);
    match (stable, lisible) {
        (true, true) => Verdict::Garder { encore: false },
        (true, false) => Verdict::Garder { encore: SystemTime::now().duration_since(apres.modifie).is_ok_and(|age| age < ENCORE_POSSIBLE) },
        (false, _) => Verdict::Revoir { en_ecriture: !lisible },
    }
}

impl Regards {
    /// `None` : personne ne le surveille. Sinon, s'il est en train de s'écrire.
    pub(super) fn etat(&self, chemin: &Path, trace: Trace) -> Option<bool> {
        self.0.get(chemin).map(|r| r.en_ecriture || r.trace != trace)
    }

    pub(super) fn trace(&self, chemin: &Path) -> Option<Trace> {
        self.0.get(chemin).map(|r| r.trace)
    }

    /// Rend vrai si ce que montrent les écrans change.
    pub(super) fn revoir(&mut self, chemin: &Path, trace: Trace, en_ecriture: bool, videos: BTreeSet<Option<Id>>) -> bool {
        if !self.0.contains_key(chemin) && self.0.len() >= REGARDS_MAX {
            return false;
        }
        let regard = self.0.entry(chemin.to_owned()).or_insert(Regard { trace, essais: 0, prochain: None, en_ecriture: false, videos: BTreeSet::new() });
        let change = regard.en_ecriture != en_ecriture;
        regard.videos.extend(videos);
        (regard.trace, regard.en_ecriture) = (trace, en_ecriture);
        let attente = PREMIER.saturating_mul(1 << regard.essais.min(16)).min(PLUS_LONG);
        regard.prochain = Some(Instant::now() + attente);
        regard.essais += 1;
        if regard.essais > ESSAIS_MAX {
            // On n'y revient plus de soi-même ; la prochaine demande d'un écran le remettra à mesurer.
            self.0.remove(chemin);
        }
        change
    }

    pub(super) fn oublier(&mut self, chemin: &Path) -> BTreeSet<Option<Id>> {
        self.0.remove(chemin).map(|r| r.videos).unwrap_or_default()
    }

    pub(super) fn prochain(&self) -> Option<Instant> {
        self.0.values().filter_map(|r| r.prochain).min()
    }

    /// Ceux dont l'heure est venue ; ils n'ont plus de prochain regard tant qu'on n'en a pas redécidé.
    pub(super) fn echus(&mut self) -> Vec<(PathBuf, Trace, bool, BTreeSet<Option<Id>>)> {
        let maintenant = Instant::now();
        let echus = self.0.iter_mut().filter(|(_, r)| r.prochain.is_some_and(|p| p <= maintenant));
        echus.map(|(chemin, r)| {
            r.prochain = None;
            (chemin.clone(), r.trace, r.en_ecriture, r.videos.clone())
        }).collect()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_fichier_qui_bouge_ou_trop_recent_ne_se_juge_pas() {
        let il_y_a = |s: u64, octets| Trace { octets, modifie: SystemTime::now() - Duration::from_secs(s) };
        let (ancien, vieux, frais) = (il_y_a(3600, 1), il_y_a(60, 1), il_y_a(0, 1));
        assert_eq!(juger(ancien, ancien, None, true), Verdict::Garder { encore: false });
        assert_eq!(juger(ancien, ancien, None, false), Verdict::Garder { encore: false });
        assert_eq!(juger(vieux, vieux, None, false), Verdict::Garder { encore: true });
        assert_eq!(juger(ancien, il_y_a(3600, 2), None, true), Verdict::Revoir { en_ecriture: true });
        // Lisible mais tout frais : il faut l'avoir vu deux fois pareil.
        assert_eq!(juger(frais, frais, None, true), Verdict::Revoir { en_ecriture: false });
        assert_eq!(juger(frais, frais, Some(frais), true), Verdict::Garder { encore: false });
        assert_eq!(juger(frais, frais, Some(frais), false), Verdict::Revoir { en_ecriture: true });
    }

    #[test]
    fn les_regards_s_espacent_et_s_arretent() {
        let mut regards = Regards::default();
        let (chemin, trace) = (Path::new("/a.mp4"), Trace { octets: 1, modifie: SystemTime::now() });
        let mut avant = Duration::ZERO;
        for _ in 0..ESSAIS_MAX {
            regards.revoir(chemin, trace, true, BTreeSet::new());
            let attente = regards.prochain().unwrap() - Instant::now();
            assert!(attente + Duration::from_millis(20) >= avant && attente <= PLUS_LONG);
            avant = attente;
        }
        regards.revoir(chemin, trace, true, BTreeSet::new());
        assert_eq!((regards.prochain(), regards.etat(chemin, trace)), (None, None));
    }
}
