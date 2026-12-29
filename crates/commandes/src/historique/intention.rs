//! Ce qu'on va écrire, noté avant de l'écrire : une coupure au milieu se termine à la réouverture.
//! L'intention reste sur cet ordinateur, pour qu'un autre ne la rejoue pas pendant qu'elle s'exécute.
use regie_langues::dit;
use super::dehors::Dehors;
use super::dossiers::{borner, Lieu, RACINE};
use super::json;
use crate::atelier::{lire_fiche_atelier, Atelier};
use crate::chemins::{lire_borne, lire_morceau, morceau, Sorte};
use crate::ecriture::{ecrire, ecrire_du_lot, effacer, jusqu_au_disque};
use crate::erreurs::{change_ailleurs, disque, ranger_plus_tard, refus};
use crate::fiches::charger;
use crate::montages;
use crate::reperes::empreinte;
use regie_formats::bornes::ACTION_OCTETS;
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

    /// Personne d'autre n'écrit cette action : en reprise, elle se refait quoi qu'il y ait à sa place.
    pub(super) fn d_historique(lieu: &Lieu, apres: Option<String>) -> Self {
        Self { fichier: lieu.chemin(), avant: None, apres }
    }

    fn de_l_historique(&self) -> bool {
        self.fichier.strip_prefix(RACINE).is_some_and(|reste| reste.starts_with('/'))
    }
}

fn trace_fichier(racine: &Path, fichier: &str) -> Result<Option<String>, Erreur> {
    Ok(lire_morceau(racine, fichier, ACTION_OCTETS)?.map(|octets| empreinte(&octets)))
}

#[derive(Serialize, Deserialize)]
pub(super) struct Intention {
    version: u32,
    ecritures: Vec<Ecriture>,
    #[serde(default)]
    dehors: Vec<Dehors>,
}

impl Intention {
    pub(super) fn new(ecritures: Vec<Ecriture>, dehors: Vec<Dehors>) -> Self {
        Self { version: 1, ecritures, dehors }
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
    // En premier : un fichier de l'utilisateur protégé, changé à l'instant, ou un disque plein, et l'action n'a pas commencé.
    let refus = match rendre(atelier, &intention) {
        Ok(true) => None,
        Ok(false) => Some(change_ailleurs()),
        Err(panne) => Some(disque(panne)),
    };
    if let Some(refus) = refus {
        effacer(&fichier).map_err(disque)?;
        return Err(refus);
    }
    derouler(atelier, &intention, false)?;
    retirer(&intention, atelier).map_err(disque)?;
    // Restée là, l'intention se rejoue sans rien changer : tout ce qu'elle dit est déjà fait.
    ranger_plus_tard(effacer(&fichier).map_err(disque).and_then(|()| borner(&atelier.racine)));
    Ok(())
}

/// Faux si l'un d'eux n'était plus celui qu'on croyait. Il n'y en a jamais plus d'un par action (`verifier::annulable`).
fn rendre(atelier: &Atelier, intention: &Intention) -> std::io::Result<bool> {
    intention.dehors.iter().filter(|d| !d.efface()).try_fold(true, |tous, d| Ok(d.faire(&atelier.racine)? && tous))
}

/// Une de ses écritures est déjà en place : il faut la finir. Sinon on peut encore y renoncer.
fn commencee(atelier: &Atelier, intention: &Intention) -> Result<bool, Erreur> {
    for ecriture in &intention.ecritures {
        if trace_fichier(&atelier.racine, &ecriture.fichier)? == ecriture.apres.as_ref().map(|texte| empreinte(texte.as_bytes())) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Après les fiches : un autre ordinateur ne voit jamais une fiche qui désigne un fichier disparu.
fn retirer(intention: &Intention, atelier: &Atelier) -> std::io::Result<()> {
    intention.dehors.iter().filter(|d| d.efface()).try_for_each(|d| d.faire(&atelier.racine).map(drop))
}

/// Ce qui ne pourrait pas se relire ne s'écrit pas : rien n'est encore commencé.
fn noter(fichier: &Path, intention: &Intention, max: u64) -> Result<(), Erreur> {
    let texte = json(intention)?;
    if texte.len() as u64 > max {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Il y a trop de choses à changer d'un seul coup. Choisis moins de vidéos à la fois.")));
    }
    ecrire(fichier, texte.as_bytes()).map_err(disque)
}

/// `reprise` : on ne recouvre pas un fichier que quelqu'un d'autre a changé depuis la coupure.
fn derouler(atelier: &Atelier, intention: &Intention, reprise: bool) -> Result<(), Erreur> {
    let mut dernier = None;
    for ecriture in &intention.ecritures {
        if reprise && !ecriture.de_l_historique() && trace_fichier(&atelier.racine, &ecriture.fichier)? != ecriture.avant {
            continue;
        }
        let cible = morceau(&atelier.racine, &ecriture.fichier, Sorte::Fichier)?;
        match &ecriture.apres {
            Some(contenu) => dernier = Some(ecrire_du_lot(&cible, contenu.as_bytes()).map_err(disque)?),
            None => effacer(&cible).map_err(disque)?,
        }
    }
    // L'intention ne partira qu'une fois tout le lot sur le disque.
    dernier.map_or(Ok(()), |fichier| jusqu_au_disque(&fichier).map_err(disque))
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
            // Un dossier de vidéos débranché ou protégé ne doit pas empêcher d'ouvrir l'atelier.
            let rendus = rendre(atelier, &intention);
            let renoncer = !matches!(rendus, Ok(true)) && !commencee(atelier, &intention)?;
            ranger_plus_tard(rendus.map(drop).map_err(disque));
            if renoncer {
                return effacer(&fichier_intention(atelier)).map_err(disque).map(|()| false);
            }
            derouler(atelier, &intention, true)?;
            ranger_plus_tard(retirer(&intention, atelier).map_err(disque));
            // La mémoire d'abord : l'intention partie, plus rien ne dirait qu'elle est en retard.
            atelier.fiche = lire_fiche_atelier(&atelier.racine)?;
            atelier.fiches = charger(&atelier.racine)?;
            atelier.elements = charger(&atelier.racine)?;
            atelier.idees = charger(&atelier.racine)?;
            atelier.questions = charger(&atelier.racine)?;
            atelier.automations = charger(&atelier.racine)?;
            atelier.montages = montages::charger(&atelier.racine)?;
            effacer(&fichier_intention(atelier)).map_err(disque)?;
            ranger_plus_tard(borner(&atelier.racine));
            Ok(true)
        }
        _ => effacer(&fichier_intention(atelier)).map_err(disque).map(|()| false),
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_action_trop_grosse_pour_se_relire_ne_s_ecrit_pas() {
        let dossier = tempfile::tempdir().unwrap();
        let (fichier, intention) = (dossier.path().join("i.json"), Intention::new(Vec::new(), Vec::new()));
        let juste = json(&intention).unwrap().len() as u64;
        assert_eq!(noter(&fichier, &intention, juste - 1).unwrap_err().code, CodeErreur::DemandeInvalide);
        assert!(!fichier.exists());
        noter(&fichier, &intention, juste).unwrap();
        assert!(lire_borne(&fichier, juste).is_ok());
    }
}
