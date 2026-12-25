//! Le ménage du disque. Régie montre, l'utilisateur coche ; ce qu'il jette va à la corbeille, jamais ailleurs.
mod chercher;
mod doublons;
mod jeter;
mod proteges;
mod restes;

pub(crate) use chercher::chercher;
pub(crate) use jeter::jeter;
pub(crate) use restes::{vider, voir};

use crate::sources::Trace;
use regie_formats::{BilanMenage, Cible, Doublon, FichierTrouve};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

pub enum PanneCorbeille {
    /// Ce disque n'en a pas.
    Absente,
    Refusee,
}

/// Donnée de l'extérieur, comme le modèle qui écoute : le cœur ne sait pas jeter, et les essais en donnent une fausse.
pub type Corbeille = Box<dyn Fn(&Path) -> Result<(), PanneCorbeille> + Send + Sync>;

/// Un fichier montré, et ce qu'il était quand la recherche l'a lu.
#[derive(Clone)]
struct Trouve {
    vu: FichierTrouve,
    trace: Trace,
}

/// Le dernier résultat de la recherche : lui seul dit ce qui peut être jeté.
struct Bilan {
    /// L'atelier fouillé : ce bilan ne dit rien d'un autre.
    racine: PathBuf,
    fait_le: String,
    doublons: Vec<Vec<Trouve>>,
    oublies: Vec<Trouve>,
    incompletes: Vec<String>,
    tronque: bool,
}

impl Bilan {
    /// Le fichier, et les autres exemplaires s'il est dans un groupe de doublons.
    fn trouver(&self, cible: &Cible) -> Option<(Trouve, Option<Vec<Trouve>>)> {
        for groupe in &self.doublons {
            if let Some(rang) = groupe.iter().position(|t| t.vu.fichier == *cible) {
                let mut autres = groupe.clone();
                return Some((autres.remove(rang), Some(autres)));
            }
        }
        self.oublies.iter().find(|t| t.vu.fichier == *cible).map(|t| (t.clone(), None))
    }

    fn retirer(&mut self, cible: &Cible) {
        self.oublies.retain(|t| t.vu.fichier != *cible);
        self.doublons.iter_mut().for_each(|g| g.retain(|t| t.vu.fichier != *cible));
    }

    /// Un seul exemplaire, ou que des protégés : il n'y a plus rien à y jeter.
    fn elaguer(&mut self) {
        self.doublons.retain(|g| g.len() > 1 && g.iter().any(|t| t.vu.utilise_par.is_none()));
    }

    fn montrer(&self) -> BilanMenage {
        let vus = |groupe: &[Trouve]| groupe.iter().map(|t| t.vu.clone()).collect::<Vec<_>>();
        let doublons = self.doublons.iter().map(|g| Doublon { octets: g.first().map_or(0, |t| t.vu.octets), exemplaires: vus(g) }).collect();
        BilanMenage { fait_le: self.fait_le.clone(), doublons, oublies: vus(&self.oublies), incompletes: self.incompletes.clone(), tronque: self.tronque }
    }
}

#[derive(Default)]
pub(crate) struct Menage {
    bilan: Mutex<Option<Bilan>>,
    /// Une demande de jeter à la fois : deux ensemble pourraient prendre chacune l'une des deux dernières copies.
    geste: Mutex<()>,
    /// Ce qu'un essai fait juste avant de lire un fichier en entier.
    #[cfg(test)]
    pub pendant: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Menage {
    /// Le seul accès au bilan : celui d'un autre atelier est oublié avant d'être rendu.
    fn bilan_de(&self, racine: &Path) -> MutexGuard<'_, Option<Bilan>> {
        let mut bilan = self.bilan.lock().unwrap_or_else(|e| e.into_inner());
        if bilan.as_ref().is_some_and(|b| b.racine != racine) {
            *bilan = None;
        }
        bilan
    }

    /// Passe par ici avant chaque lecture entière : rien hors des essais.
    fn avant_de_lire(&self) {
        #[cfg(test)]
        if let Some(geste) = self.pendant.lock().unwrap_or_else(|e| e.into_inner()).take() {
            geste();
        }
    }
}
