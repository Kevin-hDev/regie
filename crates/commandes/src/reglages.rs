//! `reglages.json` : ce qui ne vaut que pour cet ordinateur.
use crate::chemins::lire_borne;
use crate::ecriture::ecrire;
use crate::erreurs::{disque, refus, trop_recent};
use regie_formats::bornes::FICHE_OCTETS;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, Evenement, ReglagesOrdinateur, VERSION_REGLAGES};
use regie_langues::{dit, LangueAppli};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) const NOM: &str = "reglages.json";

/// Le second élément dit qu'un fichier illisible a été mis de côté.
pub(crate) fn lire(donnees: &Path) -> Result<(ReglagesOrdinateur, bool), Erreur> {
    let octets = match lire_borne(&donnees.join(NOM), FICHE_OCTETS) {
        Ok(octets) => octets,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok((ReglagesOrdinateur::default(), false)),
        // Trop gros, ou pas un fichier : illisible aussi. Vide n'est pas du JSON, il part de côté.
        Err(panne) if matches!(panne.kind(), ErrorKind::FileTooLarge | ErrorKind::InvalidInput) => Vec::new(),
        Err(panne) => return Err(disque(panne)),
    };
    match serde_json::from_slice(&octets) {
        Ok(reglages) => Ok((reglages, false)),
        Err(_) => {
            fs::rename(donnees.join(NOM), donnees.join("reglages.illisible.json")).map_err(disque)?;
            Ok((ReglagesOrdinateur::default(), true))
        }
    }
}

pub(crate) fn ecrire_reglages(donnees: &Path, reglages: &ReglagesOrdinateur) -> Result<(), Erreur> {
    if reglages.version > VERSION_REGLAGES {
        return Err(trop_recent());
    }
    let octets = serde_json::to_vec_pretty(reglages).map_err(|e| disque(e.into()))?;
    ecrire(&donnees.join(NOM), &octets).map_err(disque)
}

/// Notée avant d'être parlée : si le disque refuse, l'utilisateur ne la perd pas au lancement suivant sans l'avoir su.
pub(crate) fn changer_langue(regie: &Regie, langue: LangueAppli) -> Result<LangueAppli, Erreur> {
    {
        let mut etat = regie.etat()?;
        // La même : l'annoncer rechargerait les écrans pour rien.
        if etat.reglages.langue == Some(langue) {
            return Ok(langue);
        }
        // Les écrans se rechargent : les images d'un export repartiraient de la première.
        if regie.exporte() {
            return Err(refus(CodeErreur::Occupe, dit!("Un export est en cours. Change la langue quand il sera fini.")));
        }
        let voulus = ReglagesOrdinateur { langue: Some(langue), ..etat.reglages.clone() };
        ecrire_reglages(&regie.lieux.donnees, &voulus)?;
        etat.reglages = voulus;
    }
    regie_langues::parler(langue);
    regie.annonces.dire(Evenement::Langue);
    Ok(langue)
}
