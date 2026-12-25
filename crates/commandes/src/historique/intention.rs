//! Ce qu'on va écrire, noté avant de l'écrire : une coupure au milieu se termine à la réouverture.
//! L'intention reste sur cet ordinateur, pour qu'un autre ne la rejoue pas pendant qu'elle s'exécute.
use super::{chemin, json, Entree};
use crate::atelier::Atelier;
use crate::ecriture::{ecrire, ecrire_du_lot, effacer};
use crate::erreurs::disque;
use crate::fiches::noms;
use crate::reperes::empreinte;
use regie_formats::bornes::ACTIONS_ANNULABLES;
use regie_formats::{Erreur, Id};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub(super) struct Ecriture {
    fichier: String,
    avant: Option<String>,
    apres: Option<String>,
}

impl Ecriture {
    pub(super) fn new(racine: &Path, fichier: String, apres: Option<String>) -> Result<Self, Erreur> {
        let avant = trace_fichier(&racine.join(&fichier))?;
        Ok(Self { fichier, avant, apres })
    }
}

fn trace_fichier(chemin: &Path) -> Result<Option<String>, Erreur> {
    match std::fs::read(chemin) {
        Ok(octets) => Ok(Some(empreinte(&octets))),
        Err(panne) if panne.kind() == ErrorKind::NotFound => Ok(None),
        Err(panne) => Err(disque(panne)),
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct Intention {
    version: u32,
    ecritures: Vec<Ecriture>,
}

impl Intention {
    /// L'historique s'écrit comme le reste : la nouvelle entrée en dernier.
    pub(super) fn new(mut ecritures: Vec<Ecriture>, entree: Option<Entree>, retirer: Option<Id>) -> Result<Self, Erreur> {
        if let Some(id) = retirer {
            ecritures.push(Ecriture { fichier: chemin(&id), avant: None, apres: None });
        }
        if let Some(entree) = entree {
            ecritures.push(Ecriture { fichier: chemin(&entree.id), avant: None, apres: Some(json(&entree)?) });
        }
        Ok(Self { version: 1, ecritures })
    }
}

fn fichier_intention(atelier: &Atelier) -> PathBuf {
    atelier.donnees.join(format!("intention-{}.json", atelier.fiche.id))
}

/// Une action a été notée puis coupée : elle se fera à la prochaine occasion.
pub(crate) fn en_suspens(atelier: &Atelier) -> bool {
    fichier_intention(atelier).exists()
}

pub(super) fn executer(atelier: &Atelier, intention: Intention) -> Result<(), Erreur> {
    ecrire(&fichier_intention(atelier), json(&intention)?.as_bytes()).map_err(disque)?;
    derouler(atelier, &intention, false)
}

/// `reprise` : on ne recouvre pas un fichier que quelqu'un d'autre a changé depuis la coupure.
fn derouler(atelier: &Atelier, intention: &Intention, reprise: bool) -> Result<(), Erreur> {
    let mut dernier = None;
    for ecriture in &intention.ecritures {
        let cible = atelier.racine.join(&ecriture.fichier);
        if reprise && !ecriture.fichier.starts_with("historique/") && trace_fichier(&cible)? != ecriture.avant {
            continue;
        }
        match &ecriture.apres {
            Some(contenu) => dernier = Some(ecrire_du_lot(&cible, contenu.as_bytes()).map_err(disque)?),
            None => effacer(&cible).map_err(disque)?,
        }
    }
    // L'intention ne part qu'une fois tout le lot sur le disque.
    if let Some(fichier) = dernier {
        fichier.sync_all().map_err(disque)?;
    }
    effacer(&fichier_intention(atelier)).map_err(disque)?;
    borner(atelier)
}

pub(crate) fn terminer(atelier: &mut Atelier) -> Result<(), Erreur> {
    let octets = match std::fs::read(fichier_intention(atelier)) {
        Ok(octets) => octets,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(()),
        Err(panne) => return Err(disque(panne)),
    };
    // Écrite d'un seul geste : illisible, elle ne vient pas de cette version, et rien n'a été commencé par elle.
    match serde_json::from_slice::<Intention>(&octets) {
        Ok(intention) if intention.version == 1 => {
            derouler(atelier, &intention, true)?;
            atelier.fiches = crate::fiches::charger(&atelier.racine)?;
            atelier.fiche = crate::atelier::lire_fiche_atelier(&atelier.racine)?;
            Ok(())
        }
        _ => effacer(&fichier_intention(atelier)).map_err(disque),
    }
}

/// 100 actions au plus, les plus anciennes retirées. Leur nom les range dans le temps.
pub(super) fn borner(atelier: &Atelier) -> Result<(), Erreur> {
    let dossier = atelier.racine.join("historique");
    let entrees = noms(&dossier)?;
    for nom in entrees.iter().take(entrees.len().saturating_sub(ACTIONS_ANNULABLES)) {
        effacer(&dossier.join(nom)).map_err(disque)?;
    }
    Ok(())
}
