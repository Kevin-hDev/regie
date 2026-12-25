//! L'atelier ouvert : le créer, l'ouvrir, le relire, trouver ses sources.
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::ecriture::{ecrire, est_temporaire};
use crate::erreurs::{disque, refus, trop_recent, video_introuvable};
use crate::fiches::{self, Rangees};
use crate::horloge::{maintenant, nouvel_id};
use crate::verrou::{self, Verrou};
use crate::{etapes, historique};
use regie_formats::bornes::ATELIER_OCTETS;
use regie_formats::{CodeErreur, Element, Erreur, Fiche, FicheAtelier, Id, Idee, Modele, VERSION_ATELIER};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) struct Atelier {
    pub racine: PathBuf,
    pub donnees: PathBuf,
    pub fiche: FicheAtelier,
    pub fiches: Rangees<Fiche>,
    /// La bibliothèque.
    pub elements: Rangees<Element>,
    pub idees: Rangees<Idee>,
    _verrou: Verrou,
}

/// Le dossier où Régie copie ce qu'on lui dépose, dans l'atelier.
pub(crate) const VIDEOS: &str = "Videos";
/// Et celui où elle crée les vidéos qui n'ont encore aucune image.
pub(crate) const PROJETS: &str = "Projets";
/// Ce que la boîte à outils fabrique d'un fichier qui ne vient d'aucune source.
pub(crate) const SORTIES: &str = "Sorties";
pub(crate) const PRINCIPAL: &str = "atelier.json";
pub(crate) const SANS_IMPORTANCE: [&str; 4] = [".DS_Store", "desktop.ini", "Thumbs.db", ".verrou"];

pub(crate) fn lire_fiche_atelier(racine: &Path) -> Result<FicheAtelier, Erreur> {
    let illisible = || refus(CodeErreur::FichierIllisible, "Le fichier principal du dossier de Régie est illisible. Récupère une copie de sauvegarde, ou choisis un autre dossier.");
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
        return Err(refus(CodeErreur::Plein, "Régie retient trop de vidéos retirées. Retire un dossier de vidéos dont tu ne te sers plus, puis recommence."));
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
        let nom = entree.map_err(disque)?.file_name().to_string_lossy().into_owned();
        // Les restes d'une création coupée ne comptent pas non plus.
        if !SANS_IMPORTANCE.contains(&nom.as_str()) && !est_temporaire(&nom) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Ouvre l'atelier s'il y en a un (le modèle est alors ignoré), sinon le crée dans un dossier vide ou absent.
pub(crate) fn choisir(racine: &Path, donnees: &Path, modele: Modele) -> Result<Atelier, Erreur> {
    let principal = morceau(racine, PRINCIPAL, Sorte::Fichier)?;
    if principal.exists() {
        return ouvrir(racine, donnees);
    }
    if !vide(racine)? {
        return Err(refus(CodeErreur::DemandeInvalide, "Ce dossier contient déjà autre chose. Choisis un dossier vide, ou un nouveau dossier."));
    }
    fs::create_dir_all(racine).map_err(disque)?;
    let verrou = verrou::prendre(racine)?;
    let fiche = FicheAtelier { version: VERSION_ATELIER, id: nouvel_id(), revision: 1, listes: etapes::listes(modele), sources: Vec::new(), comptes: Vec::new(), lecons: Vec::new(), cree_le: maintenant() };
    ecrire(&principal, en_texte(&fiche)?.as_bytes()).map_err(disque)?;
    Ok(Atelier { racine: racine.into(), donnees: donnees.into(), fiche, fiches: Rangees::default(), elements: Rangees::default(), idees: Rangees::default(), _verrou: verrou })
}

pub(crate) fn ouvrir(racine: &Path, donnees: &Path) -> Result<Atelier, Erreur> {
    let verrou = verrou::prendre(racine)?;
    let fiche = lire_fiche_atelier(racine)?;
    let mut atelier = Atelier { racine: racine.into(), donnees: donnees.into(), fiche, fiches: Rangees::default(), elements: Rangees::default(), idees: Rangees::default(), _verrou: verrou };
    atelier.relire()?;
    Ok(atelier)
}

impl Atelier {
    /// Termine ce qu'une coupure a laissé, puis relit tout.
    pub(crate) fn relire(&mut self) -> Result<(), Erreur> {
        // Ceux-là ne servent que plus tard : un atelier piégé se refuse tout de suite. Les autres se lisent ici même.
        for dossier in ["historique", "textes", "couvertures", "paroles", VIDEOS, PROJETS] {
            morceau(&self.racine, dossier, Sorte::Dossier)?;
        }
        historique::terminer(self)?;
        self.fiche = lire_fiche_atelier(&self.racine)?;
        self.fiches = fiches::charger(&self.racine)?;
        self.elements = fiches::charger(&self.racine)?;
        self.idees = fiches::charger(&self.racine)?;
        Ok(())
    }

    pub(crate) fn video(&self, id: &Id) -> Result<&Fiche, Erreur> {
        self.fiches.par_id.get(id).ok_or_else(video_introuvable)
    }
}
