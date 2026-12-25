//! Ce qu'on va écrire, noté avant de l'écrire : une coupure au milieu se termine à la réouverture.
//! L'intention reste sur cet ordinateur, pour qu'un autre ne la rejoue pas pendant qu'elle s'exécute.
use super::{chemin, json, Entree};
use crate::atelier::{lire_fiche_atelier, Atelier};
use crate::chemins::{lire_borne, lire_morceau, morceau, Sorte};
use crate::ecriture::{ecrire, ecrire_du_lot, effacer};
use crate::erreurs::{disque, ranger_plus_tard, refus};
use crate::fiches::ids;
use crate::reperes::empreinte;
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTION_OCTETS};
use regie_formats::{CodeErreur, Erreur, Id};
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
        let avant = trace_fichier(racine, &fichier)?;
        Ok(Self { fichier, avant, apres })
    }
}

fn trace_fichier(racine: &Path, fichier: &str) -> Result<Option<String>, Erreur> {
    Ok(lire_morceau(racine, fichier, ACTION_OCTETS)?.map(|octets| empreinte(&octets)))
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

const TETE: &str = "intention-";

fn fichier_intention(atelier: &Atelier) -> PathBuf {
    atelier.donnees.join(format!("{TETE}{}.json", atelier.fiche.id))
}

pub(crate) fn est_une_intention(nom: &str) -> bool {
    nom.strip_prefix(TETE).and_then(|n| n.strip_suffix(".json")).is_some_and(|id| Id::try_from(id.to_owned()).is_ok())
}

/// Une action a été notée puis coupée : elle se fera à la prochaine occasion.
pub(crate) fn en_suspens(atelier: &Atelier) -> bool {
    fichier_intention(atelier).exists()
}

pub(super) fn executer(atelier: &Atelier, intention: Intention) -> Result<(), Erreur> {
    let fichier = fichier_intention(atelier);
    noter(&fichier, &intention, ACTION_OCTETS)?;
    derouler(atelier, &intention, false)?;
    // Restée là, l'intention se rejoue sans rien changer : tout ce qu'elle dit est déjà fait.
    ranger_plus_tard(effacer(&fichier).map_err(disque).and_then(|()| borner(atelier)));
    Ok(())
}

/// Ce qui ne pourrait pas se relire ne s'écrit pas : rien n'est encore commencé.
fn noter(fichier: &Path, intention: &Intention, max: u64) -> Result<(), Erreur> {
    let texte = json(intention)?;
    if texte.len() as u64 > max {
        return Err(refus(CodeErreur::DemandeInvalide, "Il y a trop de choses à changer d'un seul coup. Choisis moins de vidéos à la fois."));
    }
    ecrire(fichier, texte.as_bytes()).map_err(disque)
}

/// `reprise` : on ne recouvre pas un fichier que quelqu'un d'autre a changé depuis la coupure.
fn derouler(atelier: &Atelier, intention: &Intention, reprise: bool) -> Result<(), Erreur> {
    let mut dernier = None;
    for ecriture in &intention.ecritures {
        if reprise && !ecriture.fichier.starts_with("historique/") && trace_fichier(&atelier.racine, &ecriture.fichier)? != ecriture.avant {
            continue;
        }
        let cible = morceau(&atelier.racine, &ecriture.fichier, Sorte::Fichier)?;
        match &ecriture.apres {
            Some(contenu) => dernier = Some(ecrire_du_lot(&cible, contenu.as_bytes()).map_err(disque)?),
            None => effacer(&cible).map_err(disque)?,
        }
    }
    // L'intention ne partira qu'une fois tout le lot sur le disque.
    dernier.map_or(Ok(()), |fichier| fichier.sync_all().map_err(disque))
}

/// Vrai si une action coupée vient de se finir : la mémoire a changé.
pub(crate) fn terminer(atelier: &mut Atelier) -> Result<bool, Erreur> {
    let octets = match lire_borne(&fichier_intention(atelier), ACTION_OCTETS) {
        Ok(octets) => octets,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(false),
        Err(panne) => return Err(disque(panne)),
    };
    // Écrite d'un seul geste : illisible, elle ne vient pas de cette version, et rien n'a été commencé par elle.
    match serde_json::from_slice::<Intention>(&octets) {
        Ok(intention) if intention.version == 1 => {
            // Dossier débranché : ses fiches absentes passeraient pour changées par quelqu'un d'autre, et l'intention partirait sans elles.
            lire_fiche_atelier(&atelier.racine)?;
            derouler(atelier, &intention, true)?;
            // La mémoire d'abord : l'intention partie, plus rien ne dirait qu'elle est en retard.
            atelier.fiche = lire_fiche_atelier(&atelier.racine)?;
            atelier.fiches = crate::fiches::charger(&atelier.racine)?;
            effacer(&fichier_intention(atelier)).map_err(disque)?;
            ranger_plus_tard(borner(atelier));
            Ok(true)
        }
        _ => effacer(&fichier_intention(atelier)).map_err(disque).map(|()| false),
    }
}

/// 100 actions au plus, les plus anciennes retirées. Leur nom les range dans le temps.
pub(super) fn borner(atelier: &Atelier) -> Result<(), Erreur> {
    let entrees = ids(&atelier.racine, "historique", ".json")?;
    for id in entrees.iter().take(entrees.len().saturating_sub(ACTIONS_ANNULABLES)) {
        effacer(&morceau(&atelier.racine, &chemin(id), Sorte::Fichier)?).map_err(disque)?;
    }
    Ok(())
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_action_trop_grosse_pour_se_relire_ne_s_ecrit_pas() {
        let dossier = tempfile::tempdir().unwrap();
        let (fichier, intention) = (dossier.path().join("i.json"), Intention { version: 1, ecritures: Vec::new() });
        let juste = json(&intention).unwrap().len() as u64;
        assert_eq!(noter(&fichier, &intention, juste - 1).unwrap_err().code, CodeErreur::DemandeInvalide);
        assert!(!fichier.exists());
        noter(&fichier, &intention, juste).unwrap();
        assert!(lire_borne(&fichier, juste).is_ok());
    }
}
