//! Ce que `Regie` garde en mémoire, et comment elle y retrouve l'atelier et les sources.
use regie_langues::dit;
use crate::annonces::Annonces;
use crate::atelier::{self, Atelier};
use crate::autorisations::Autorisations;
use crate::chemins::{dedans, resoudre};
use crate::erreurs::refus;
use crate::exemple::Place;
use crate::sources::Sons;
use crate::{historique, sauvegardes};
use regie_formats::{CodeErreur, Erreur, Evenement, Fiche, Id, ReglagesOrdinateur};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

pub(crate) struct Etat {
    pub ferme: bool,
    pub autorisations: Autorisations,
    pub reglages: ReglagesOrdinateur,
    pub atelier: Option<Atelier>,
    pub sons: Sons,
    /// Le message de la dernière sauvegarde du jour, si elle a échoué.
    pub sauvegarde_ratee: Option<String>,
    /// Annoncés une fois le verrou de l'état rendu.
    pub annonces: Vec<Evenement>,
}

/// Refusé une fois Régie fermée : un travail qui finit trop tard n'écrit plus rien.
pub(crate) fn ouvrir(etat: &Mutex<Etat>) -> Result<MutexGuard<'_, Etat>, Erreur> {
    let etat = etat.lock().unwrap_or_else(|e| e.into_inner());
    if etat.ferme {
        return Err(refus(CodeErreur::Arrete, dit!("Régie est en train de se fermer. Relance-la.")));
    }
    Ok(etat)
}

/// Verrou rendu : une oreille peut rappeler `agir`.
pub(crate) fn diffuser(etat: &Mutex<Etat>, annonces: &Annonces) {
    let en_attente = std::mem::take(&mut etat.lock().unwrap_or_else(|e| e.into_inner()).annonces);
    en_attente.into_iter().for_each(|a| annonces.dire(a));
}

/// Où sont les sources sur cet ordinateur.
pub(crate) struct Sources {
    lieux: BTreeMap<Id, String>,
    /// Le dossier de Régie : il a pu venir de quelqu'un d'autre.
    atelier: Option<PathBuf>,
}

impl Sources {
    pub(crate) fn racine(&self, source: &Id) -> Result<PathBuf, Erreur> {
        let lieu = self.lieux.get(source).map(Path::new).filter(|lieu| match self.atelier.as_deref().map(|a| (a, lieu.strip_prefix(a))) {
            Some((atelier, Ok(reste))) => dedans(atelier, reste).is_ok(),
            _ => true,
        });
        let lieu = lieu.and_then(|l| dunce::canonicalize(l).ok()).filter(|l| l.is_dir());
        lieu.ok_or_else(|| refus(CodeErreur::SourceAbsente, dit!("Le dossier de cette vidéo n'est pas là. Branche le disque, ou désigne à nouveau le dossier.")))
    }

    /// Une de ces places est-elle dans un projet ?
    pub(crate) fn contiennent(&self, places: &[(&Path, u64)]) -> bool {
        self.lieux.keys().any(|id| self.racine(id).is_ok_and(|racine| places.iter().any(|(place, _)| place.starts_with(&racine))))
    }

    pub(crate) fn fichier(&self, fiche: &Fiche, relatif: &str) -> Result<PathBuf, Erreur> {
        resoudre(&self.racine(&fiche.source)?, relatif)
    }
}

/// Où est chaque source, cherchée une seule fois sur le disque : pour une action qui regarde mille vidéos.
pub(crate) struct Racines {
    sources: Sources,
    trouvees: BTreeMap<Id, Option<PathBuf>>,
}

impl Racines {
    pub(crate) fn new(sources: Sources) -> Self {
        Self { sources, trouvees: BTreeMap::new() }
    }

    pub(crate) fn de(&mut self, source: &Id) -> Option<&Path> {
        let Self { sources, trouvees } = self;
        trouvees.entry(source.clone()).or_insert_with(|| sources.racine(source).ok()).as_deref()
    }
}

impl Etat {
    pub(crate) fn sources(&self) -> Sources {
        Sources { lieux: self.reglages.emplacements().clone(), atelier: self.reglages.atelier.as_ref().map(PathBuf::from) }
    }

    /// L'atelier ouvert, sans rien en suspens : toutes les actions passent par ici. L'ouvre à la première demande, à l'emplacement
    /// noté, ou dans l'exemple si on y est.
    pub(crate) fn atelier(&mut self, donnees: &Path) -> Result<&mut Atelier, Erreur> {
        if self.atelier.is_none() {
            let (racine, donnees) = match self.reglages.exemple {
                Some(_) => {
                    let place = Place::dans(donnees);
                    (Some(place.atelier), place.ordinateur)
                }
                None => (self.reglages.atelier.as_ref().map(PathBuf::from), donnees.to_owned()),
            };
            let racine = racine.filter(|r| atelier::est_un_atelier(r)).ok_or_else(pas_d_atelier)?;
            self.atelier = Some(atelier::ouvrir(&racine, &donnees)?);
        }
        // Coupé en route, l'atelier est à moitié d'hier et à moitié d'aujourd'hui : rien ne se lit avant la fin.
        sauvegardes::reprendre(self, donnees)?;
        let atelier = self.atelier.as_mut().ok_or_else(pas_d_atelier)?;
        // Une action coupée se finit avant que la suivante lise quoi que ce soit : la mémoire ne la connaît pas encore.
        if historique::terminer(atelier)? {
            self.annonces.extend([Evenement::Videos { videos: None }, Evenement::Bibliotheque, Evenement::Idees, Evenement::Questions, Evenement::Automations]);
        }
        Ok(atelier)
    }
}

fn pas_d_atelier() -> Erreur {
    refus(CodeErreur::PasDAtelier, dit!("Régie n'a pas encore de dossier. Choisis-en un d'abord."))
}
