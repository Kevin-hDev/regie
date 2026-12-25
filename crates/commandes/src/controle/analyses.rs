//! Où en est la mesure de chaque fichier. Celle qui a été arrêtée ou ratée ne repart pas seule tant que Régie tourne.
use crate::medias::{Analyse, Medias};
use regie_formats::Repere;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// Une par vidéo au plus, et quelques versions de chacune.
const CONNUES_MAX: usize = 5_000;

#[derive(Clone, Debug)]
pub(crate) enum Sort {
    EnCours,
    Faite(Arc<Analyse>),
    Arretee,
    Ratee,
}

/// Par clé de cache : une autre version du fichier en a une autre. Verrou jamais tenu pendant qu'un fichier se lit.
#[derive(Default)]
pub(crate) struct Analyses(Mutex<HashMap<String, Sort>>);

impl Analyses {
    fn connues(&self) -> MutexGuard<'_, HashMap<String, Sort>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `None` : jamais mesuré, ou la mesure gardée ne se lit plus. `la` : ce qu'on vient de lire du fichier. Un autre de même taille et de même date a la même clé, pas la même mesure.
    pub(super) fn sort(&self, medias: &Medias, cle: &str, la: Option<&Repere>) -> Option<Sort> {
        let du_meme = |faite: &Analyse| la.is_none_or(|la| *la == faite.repere);
        let mut connues = self.connues();
        if matches!(connues.get(cle), Some(Sort::Faite(faite)) if !du_meme(faite)) {
            connues.remove(cle);
        }
        let connue = connues.get(cle).cloned();
        drop(connues);
        connue.or_else(|| {
            let gardee = Arc::new(medias.analyse_gardee(cle).filter(du_meme)?);
            let mut connues = self.connues();
            faire_de_la_place(&mut connues);
            Some(connues.entry(cle.to_owned()).or_insert(Sort::Faite(gardee)).clone())
        })
    }

    /// Une seule mesure par version du fichier, qu'elle ait réussi ou non.
    pub(super) fn reserver(self: &Arc<Self>, cle: &str) -> Option<Place> {
        let mut connues = self.connues();
        if connues.contains_key(cle) {
            return None;
        }
        faire_de_la_place(&mut connues);
        connues.insert(cle.to_owned(), Sort::EnCours);
        Some(Place { analyses: Arc::clone(self), cle: cle.to_owned(), sort: Sort::Arretee })
    }

    /// L'utilisateur la redemande.
    pub(super) fn oublier_l_echec(&self, cle: &str) {
        let mut connues = self.connues();
        if matches!(connues.get(cle), Some(Sort::Arretee | Sort::Ratee)) {
            connues.remove(cle);
        }
    }
}

/// Les mesures faites d'abord : elles se retrouvent dans le cache.
fn faire_de_la_place(connues: &mut HashMap<String, Sort>) {
    if connues.len() >= CONNUES_MAX {
        connues.retain(|_, sort| !matches!(sort, Sort::Faite(_)));
    }
    if connues.len() >= CONNUES_MAX {
        connues.retain(|_, sort| matches!(sort, Sort::EnCours));
    }
}

/// La mesure en route d'un fichier. Lâchée sans rien dire, elle a été arrêtée avant de commencer.
pub(super) struct Place {
    analyses: Arc<Analyses>,
    cle: String,
    sort: Sort,
}

impl Place {
    pub(super) fn conclure(mut self, sort: Sort) {
        self.sort = sort;
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.analyses.connues().insert(std::mem::take(&mut self.cle), self.sort.clone());
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_mesure_a_la_fois_et_l_arretee_attend_qu_on_la_redemande() {
        let analyses = Arc::new(Analyses::default());
        let place = analyses.reserver("a").unwrap();
        analyses.oublier_l_echec("a");
        assert!(analyses.reserver("a").is_none(), "elle est en route");
        drop(place);
        assert!(matches!(analyses.connues()["a"], Sort::Arretee) && analyses.reserver("a").is_none());
        analyses.oublier_l_echec("a");
        analyses.reserver("a").unwrap().conclure(Sort::Ratee);
        assert!(matches!(analyses.connues()["a"], Sort::Ratee) && analyses.reserver("a").is_none());
    }

    #[test]
    fn la_memoire_est_bornee_et_garde_ce_qui_est_en_route() {
        let analyses = Arc::new(Analyses::default());
        let _en_route = analyses.reserver("en route").unwrap();
        (0..CONNUES_MAX + 10).for_each(|i| drop(analyses.reserver(&i.to_string())));
        let connues = analyses.connues();
        assert!(connues.len() <= CONNUES_MAX && matches!(connues["en route"], Sort::EnCours));
    }
}
