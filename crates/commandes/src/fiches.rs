//! `fiches/<id>.json` : lire, ranger ce qui n'en est pas une, préparer une écriture.
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::erreurs::{change_ailleurs, disque, trop_recent};
use crate::fusion::fusionner;
use crate::horloge::maintenant;
use crate::reperes::{empreinte, inconnu};
use regie_formats::bornes::{FICHE_OCTETS, VIDEOS_MAX};
use regie_formats::{CodeErreur, Erreur, Fiche, Id, VERSION_FICHE};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const SIGNALES_MAX: usize = 100;

#[derive(Default)]
pub(crate) struct Fiches {
    pub par_id: BTreeMap<Id, Fiche>,
    pub illisibles: Vec<String>,
    pub conflits: Vec<String>,
}

pub(crate) fn chemin(id: &Id) -> String {
    format!("fiches/{id}.json")
}

/// Absente : `None`. Présente mais illisible : erreur, on ne l'écrasera pas.
pub(crate) fn lire(atelier: &Path, id: &Id) -> Result<Option<Fiche>, Erreur> {
    let Some(octets) = lire_morceau(atelier, &chemin(id), FICHE_OCTETS)? else { return Ok(None) };
    serde_json::from_slice(&octets).map(Some).map_err(|_| Erreur::new(CodeErreur::FichierIllisible, "La fiche de cette vidéo est illisible. Récupère une copie de sauvegarde de l'atelier."))
}

pub(crate) fn charger(atelier: &Path) -> Result<Fiches, Erreur> {
    let mut rendu = Fiches::default();
    // Les copies « en conflit » d'`atelier.json` se posent à la racine.
    for nom in noms(atelier)? {
        if nom.starts_with("atelier") && nom.ends_with(".json") && nom != "atelier.json" {
            rendu.conflits.push(nom);
        }
    }
    for nom in noms(&morceau(atelier, "fiches", Sorte::Dossier)?)? {
        let Some(souche) = nom.strip_suffix(".json") else { continue };
        let signaler = |liste: &mut Vec<String>| {
            if liste.len() < SIGNALES_MAX {
                liste.push(nom.clone());
            }
        };
        // Une vraie fiche porte le nom de son identifiant : tout autre nom est la copie d'un service de synchronisation.
        let Ok(id) = Id::try_from(souche.to_owned()) else {
            signaler(&mut rendu.conflits);
            continue;
        };
        match lire(atelier, &id) {
            Ok(Some(fiche)) if fiche.id != id => signaler(&mut rendu.conflits),
            Ok(Some(fiche)) if rendu.par_id.len() < VIDEOS_MAX => {
                rendu.par_id.insert(id, fiche);
            }
            Ok(Some(_)) => signaler(&mut rendu.illisibles),
            Ok(None) => {}
            Err(_) => signaler(&mut rendu.illisibles),
        }
    }
    Ok(rendu)
}

/// Les fichiers que Régie a nommés elle-même dans un dossier de l'atelier, triés. Tout le reste n'est pas à elle.
pub(crate) fn ids(atelier: &Path, dossier: &str, extension: &str) -> Result<Vec<Id>, Erreur> {
    let dossier = morceau(atelier, dossier, Sorte::Dossier)?;
    let ordinaire = |nom: &String| dossier.join(nom).symlink_metadata().is_ok_and(|infos| infos.is_file());
    Ok(noms(&dossier)?.iter().filter(|nom| ordinaire(nom)).filter_map(|nom| Id::try_from(nom.strip_suffix(extension)?.to_owned()).ok()).collect())
}

/// Les fichiers visibles d'un dossier, triés ; vide s'il n'existe pas.
fn noms(dossier: &Path) -> Result<Vec<String>, Erreur> {
    let entrees = match fs::read_dir(dossier) {
        Ok(e) => e,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(panne) => return Err(disque(panne)),
    };
    let mut noms = Vec::new();
    for entree in entrees {
        let nom = entree.map_err(disque)?.file_name().to_string_lossy().into_owned();
        if !nom.starts_with('.') {
            noms.push(nom);
        }
    }
    noms.sort();
    Ok(noms)
}

/// L'empreinte du contenu, sans le numéro ni la date d'écriture : annuler rend le même état sous un autre numéro.
/// Sans les repères non plus : une relecture les reprend, et cela n'empêche pas d'annuler ce qui précède.
pub(crate) fn trace(fiche: &Fiche) -> Result<String, Erreur> {
    let mut nue = Fiche { revision: 0, modifiee_le: String::new(), ..fiche.clone() };
    nue.pieces.values_mut().for_each(|p| p.repere = inconnu(0));
    serde_json::to_vec(&nue).map(|o| empreinte(&o)).map_err(|e| disque(e.into()))
}

/// La fiche à écrire. `base` : celle qu'on avait lue ; `sur_disque` : celle qui vient d'être relue.
pub(crate) fn reposer(base: Option<&Fiche>, voulue: &Fiche, sur_disque: Option<&Fiche>) -> Result<Fiche, Erreur> {
    if sur_disque.is_some_and(|d| d.version > VERSION_FICHE) {
        return Err(trop_recent());
    }
    let mut rendue = match (base, sur_disque) {
        (Some(base), Some(sur_disque)) if base != sur_disque => {
            let en_valeur = |f: &Fiche| serde_json::to_value(Fiche { revision: 0, modifiee_le: String::new(), ..f.clone() }).map_err(|e| disque(e.into()));
            let fusion = fusionner(&en_valeur(base)?, &en_valeur(voulue)?, &en_valeur(sur_disque)?).ok_or_else(change_ailleurs)?;
            serde_json::from_value(fusion).map_err(|_| change_ailleurs())?
        }
        // Effacée ou réapparue ailleurs.
        (Some(_), None) | (None, Some(_)) => return Err(change_ailleurs()),
        _ => voulue.clone(),
    };
    rendue.revision = sur_disque.map_or(voulue.revision, |d| d.revision).saturating_add(1);
    rendue.modifiee_le = maintenant();
    Ok(rendue)
}
