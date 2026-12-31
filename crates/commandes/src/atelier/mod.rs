//! L'atelier ouvert : le créer, l'ouvrir, le relire.
mod convertir;
mod dossiers;

pub(crate) use dossiers::*;

use regie_langues::dit;
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::ecriture::{ecrire, est_temporaire};
use crate::erreurs::{disque, refus, trop_recent, video_introuvable};
use crate::fiches::{self, Rangees};
use crate::horloge::{maintenant, nouvel_id};
use crate::montages::{self, MontageResume};
use crate::verrou::{self, Verrou};
use crate::{etapes, historique};
use regie_formats::bornes::ATELIER_OCTETS;
use regie_formats::{Automation, CodeErreur, Element, Erreur, Fiche, FicheAtelier, Id, Idee, Modele, Question, VERSION_ATELIER};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) struct Atelier {
    /// Le dossier des notes de Régie, « Données de Régie ». Celui que l'utilisateur a choisi est `lieu()`.
    pub racine: PathBuf,
    pub donnees: PathBuf,
    pub fiche: FicheAtelier,
    pub fiches: Rangees<Fiche>,
    /// La bibliothèque.
    pub elements: Rangees<Element>,
    pub idees: Rangees<Idee>,
    pub questions: Rangees<Question>,
    pub automations: Rangees<Automation>,
    /// Un résumé de chacun : la liste des vidéos, le ménage et la bibliothèque s'en servent à chaque passage.
    pub montages: BTreeMap<Id, MontageResume>,
    _verrou: Verrou,
}

pub(crate) const SANS_IMPORTANCE: [&str; 4] = [".DS_Store", "desktop.ini", "Thumbs.db", verrou::NOM];

pub(crate) fn lire_fiche_atelier(racine: &Path) -> Result<FicheAtelier, Erreur> {
    let illisible = || refus(CodeErreur::FichierIllisible, dit!("Le fichier principal du dossier de Régie est illisible. Récupère une copie de sauvegarde, ou choisis un autre dossier."));
    let octets = lire_morceau(racine, PRINCIPAL, ATELIER_OCTETS)?.ok_or_else(|| disque(ErrorKind::NotFound.into()))?;
    let valeur: serde_json::Value = serde_json::from_slice(&octets).map_err(|_| illisible())?;
    let recent = valeur.get("version").and_then(|v| v.as_u64()).is_some_and(|v| v > u64::from(VERSION_ATELIER));
    let refuse = || if recent { trop_recent() } else { illisible() };
    let fiche: FicheAtelier = serde_json::from_value(valeur).map_err(|_| refuse())?;
    fiche.verifier().map_err(|_| refuse())?;
    Ok(fiche)
}

/// Ce qui s'écrit dans `atelier.json` : refusé d'avance si Régie ne pouvait plus le relire.
pub(crate) fn en_texte(fiche: &FicheAtelier) -> Result<String, Erreur> {
    fiche.verifier()?;
    let texte = serde_json::to_string_pretty(fiche).map_err(|e| disque(e.into()))?;
    if texte.len() as u64 > ATELIER_OCTETS {
        return Err(refus(CodeErreur::Plein, dit!("Régie retient trop de vidéos retirées. Retire un dossier de vidéos dont tu ne te sers plus, puis recommence.")));
    }
    Ok(texte)
}

pub(crate) fn vide(racine: &Path) -> Result<bool, Erreur> {
    let entrees = match fs::read_dir(racine) {
        Ok(e) => e,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(true),
        Err(panne) if panne.kind() == ErrorKind::NotADirectory => return Ok(false),
        Err(panne) => return Err(disque(panne)),
    };
    for entree in entrees {
        let entree = entree.map_err(disque)?;
        let nom = entree.file_name().to_string_lossy().into_owned();
        // Les restes d'une création coupée ne comptent pas non plus.
        let reste = SANS_IMPORTANCE.contains(&nom.as_str()) || est_temporaire(&nom);
        if !(reste || est_a_nous(&nom) && entree.file_type().map_err(disque)?.is_dir() && vide(&entree.path())?) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Ouvre l'atelier s'il y en a un (le modèle est alors ignoré), sinon le crée dans un dossier vide ou absent.
pub(crate) fn choisir(lieu: &Path, donnees: &Path, modele: Modele) -> Result<Atelier, Erreur> {
    if est_un_atelier(lieu) {
        return ouvrir(lieu, donnees);
    }
    if !vide(lieu)? {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce dossier contient déjà autre chose. Choisis un dossier vide, ou un nouveau dossier.")));
    }
    let racine = creer(lieu, DONNEES)?;
    let verrou = verrou::prendre(&racine)?;
    creer_les_visibles(lieu)?;
    let fiche = FicheAtelier { version: 1, id: nouvel_id(), revision: 1, listes: etapes::listes(modele), sources: Vec::new(), comptes: Vec::new(), lecons: Vec::new(), polices_retirees: Vec::new(), cree_le: maintenant() };
    ecrire(&morceau(&racine, PRINCIPAL, Sorte::Fichier)?, en_texte(&fiche)?.as_bytes()).map_err(disque)?;
    Ok(Atelier { racine, donnees: donnees.into(), fiche, fiches: Rangees::default(), elements: Rangees::default(), idees: Rangees::default(), questions: Rangees::default(), automations: Rangees::default(), montages: BTreeMap::new(), _verrou: verrou })
}

pub(crate) fn ouvrir(lieu: &Path, donnees: &Path) -> Result<Atelier, Erreur> {
    convertir::a_convertir(lieu)?;
    let racine = creer(lieu, DONNEES)?;
    let verrou = verrou::prendre(&racine)?;
    convertir::convertir(lieu, &racine)?;
    let fiche = lire_fiche_atelier(&racine)?;
    let mut atelier = Atelier { racine, donnees: donnees.into(), fiche, fiches: Rangees::default(), elements: Rangees::default(), idees: Rangees::default(), questions: Rangees::default(), automations: Rangees::default(), montages: BTreeMap::new(), _verrou: verrou };
    atelier.relire()?;
    Ok(atelier)
}

impl Atelier {
    pub(crate) fn lieu(&self) -> &Path {
        dossiers::lieu(&self.racine)
    }

    /// Termine ce qu'une coupure a laissé, puis relit tout.
    pub(crate) fn relire(&mut self) -> Result<(), Erreur> {
        // Certains ne servent que plus tard : un atelier piégé se refuse tout de suite.
        for dossier in D_ELLE {
            morceau(&self.racine, dossier, Sorte::Dossier)?;
        }
        morceau(self.lieu(), MES_VIDEOS, Sorte::Dossier)?;
        historique::terminer(self)?;
        self.fiche = lire_fiche_atelier(&self.racine)?;
        self.fiches = fiches::charger(&self.racine)?;
        self.elements = fiches::charger(&self.racine)?;
        self.idees = fiches::charger(&self.racine)?;
        self.questions = fiches::charger(&self.racine)?;
        self.automations = fiches::charger(&self.racine)?;
        self.montages = montages::charger(&self.racine)?;
        Ok(())
    }

    pub(crate) fn video(&self, id: &Id) -> Result<&Fiche, Erreur> {
        self.fiches.par_id.get(id).ok_or_else(video_introuvable)
    }
}
