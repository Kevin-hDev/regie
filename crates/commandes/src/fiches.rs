//! Ce qui se range un par fichier dans l'atelier, sous son identifiant : les fiches des vidéos, celles de la bibliothèque, les idées.
//! Lire, ranger ce qui n'en est pas une, préparer une écriture.
mod video;

use crate::atelier::{Atelier, PRINCIPAL};
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::erreurs::{change_ailleurs, disque, trop_recent};
use crate::fusion::fusionner;
use crate::historique::Defaire;
use crate::horloge::maintenant;
use crate::reperes::empreinte;
use regie_formats::{CodeErreur, Erreur, Id};
use serde::{de::DeserializeOwned, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) use video::{chemin, fichiers};

const SIGNALES_MAX: usize = 100;

pub(crate) trait Rangee: Clone + PartialEq + Serialize + DeserializeOwned {
    const DOSSIER: &'static str;
    const VERSION: u32;
    const OCTETS: u64;
    /// Toutes ensemble : au-delà, elles ne se rechargeraient plus toutes.
    const OCTETS_EN_TOUT: u64;
    const NOMBRE: usize;
    fn illisible() -> &'static str;
    fn trop_lourdes() -> &'static str;

    fn trop_nombreuses() -> String;
    fn id(&self) -> &Id;
    fn version(&self) -> u32;
    /// Le numéro et la date de la dernière écriture.
    fn ecriture(&mut self) -> (&mut u32, &mut String);
    fn verifier(&self) -> Result<(), Erreur>;
    /// Écarte ce qu'un fichier retouché à la main a d'impossible, plutôt que de perdre la fiche entière.
    fn reparer(&mut self) {}
    /// Remet en ordre ce que réunir deux ordinateurs a pu mêler.
    fn ranger(&mut self) {}
    /// Ne garde que ce que l'utilisateur a décidé : le reste peut changer sans empêcher d'annuler ce qui précède.
    fn oublier_le_reste(&mut self) {}
    /// Celle qu'une annulation remet à la place d'`actuelle`.
    fn rendue(self, _actuelle: &Self) -> Self {
        self
    }
    fn defaire(id: Id, avant: Option<Box<Self>>, apres: Option<String>) -> Defaire;
    fn rangees(atelier: &mut Atelier) -> &mut Rangees<Self>;
}

pub(crate) struct Rangees<T> {
    pub par_id: BTreeMap<Id, T>,
    /// Ce qu'elles pèsent sur le disque.
    pub octets: u64,
    pub illisibles: Vec<String>,
    pub conflits: Vec<String>,
}

impl<T> Default for Rangees<T> {
    fn default() -> Self {
        Self { par_id: BTreeMap::new(), octets: 0, illisibles: Vec::new(), conflits: Vec::new() }
    }
}

impl<T> Rangees<T> {
    pub(crate) fn rafraichir(&mut self, id: &Id, valeur: Option<T>) {
        match valeur {
            Some(valeur) => self.par_id.insert(id.clone(), valeur),
            None => self.par_id.remove(id),
        };
    }
}

pub(crate) fn chemin_de<T: Rangee>(id: &Id) -> String {
    format!("{}/{id}.json", T::DOSSIER)
}

/// Absente : `None`. Présente mais illisible : erreur, on ne l'écrasera pas.
pub(crate) fn lire<T: Rangee>(atelier: &Path, id: &Id) -> Result<Option<T>, Erreur> {
    lire_encore(atelier, id, &mut { T::OCTETS })
}

/// Pour en lire beaucoup. `reste` : ce qu'on peut encore lire en tout ; ce qui n'y tient plus n'est pas ouvert, et passe pour illisible.
pub(crate) fn lire_encore<T: Rangee>(atelier: &Path, id: &Id, reste: &mut u64) -> Result<Option<T>, Erreur> {
    let Some(octets) = lire_morceau(atelier, &chemin_de::<T>(id), T::OCTETS.min(*reste))? else { return Ok(None) };
    *reste -= octets.len() as u64;
    let illisible = || Erreur::new(CodeErreur::FichierIllisible, T::illisible());
    let mut lue: T = serde_json::from_slice(&octets).map_err(|_| illisible())?;
    lue.verifier().map_err(|_| illisible())?;
    lue.reparer();
    Ok(Some(lue))
}

pub(crate) fn charger<T: Rangee>(atelier: &Path) -> Result<Rangees<T>, Erreur> {
    charger_au_plus(atelier, T::OCTETS_EN_TOUT)
}

fn signaler(liste: &mut Vec<String>, nom: String) {
    if liste.len() < SIGNALES_MAX {
        liste.push(nom);
    }
}

/// Les copies « en conflit » d'`atelier.json`, qui se posent à la racine.
pub(crate) fn conflits_du_principal(atelier: &Path) -> Result<Vec<String>, Erreur> {
    Ok(noms(atelier)?.into_iter().filter(|nom| nom.starts_with("atelier") && nom.ends_with(".json") && nom != PRINCIPAL).take(SIGNALES_MAX).collect())
}

fn charger_au_plus<T: Rangee>(atelier: &Path, max: u64) -> Result<Rangees<T>, Erreur> {
    let (mut rendu, mut reste) = (Rangees::default(), max);
    for nom in noms(&morceau(atelier, T::DOSSIER, Sorte::Dossier)?)? {
        let Some(souche) = nom.strip_suffix(".json") else { continue };
        // Une vraie fiche porte le nom de son identifiant : tout autre nom est la copie d'un service de synchronisation.
        let Ok(id) = Id::try_from(souche.to_owned()) else {
            signaler(&mut rendu.conflits, nom);
            continue;
        };
        if rendu.par_id.len() == T::NOMBRE {
            signaler(&mut rendu.illisibles, nom);
            continue;
        }
        match lire_encore::<T>(atelier, &id, &mut reste) {
            Ok(Some(valeur)) if *valeur.id() != id => signaler(&mut rendu.conflits, nom),
            Ok(Some(valeur)) => {
                rendu.par_id.insert(id, valeur);
            }
            Ok(None) => {}
            Err(_) => signaler(&mut rendu.illisibles, nom),
        }
    }
    rendu.octets = max - reste;
    Ok(rendu)
}

/// Les fichiers que Régie a nommés elle-même dans un dossier de l'atelier, triés. Tout le reste n'est pas à elle.
pub(crate) fn ids(atelier: &Path, dossier: &str, extension: &str) -> Result<Vec<Id>, Erreur> {
    let dossier = morceau(atelier, dossier, Sorte::Dossier)?;
    let ordinaire = |nom: &String| dossier.join(nom).symlink_metadata().is_ok_and(|infos| infos.is_file());
    Ok(noms(&dossier)?.iter().filter(|nom| ordinaire(nom)).filter_map(|nom| Id::try_from(nom.strip_suffix(extension)?.to_owned()).ok()).collect())
}

/// Les vrais dossiers qui portent un identifiant, comme ceux que Régie range par vidéo.
pub(crate) fn sous_dossiers(atelier: &Path, dossier: &str) -> Result<Vec<Id>, Erreur> {
    let dossier = morceau(atelier, dossier, Sorte::Dossier)?;
    let vrai = |nom: &String| dossier.join(nom).symlink_metadata().is_ok_and(|infos| infos.is_dir());
    Ok(noms(&dossier)?.into_iter().filter(vrai).filter_map(|nom| Id::try_from(nom).ok()).collect())
}

/// Les fichiers visibles d'un dossier, triés ; vide s'il n'existe pas.
pub(crate) fn noms(dossier: &Path) -> Result<Vec<String>, Erreur> {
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

fn sans_ecriture<T: Rangee>(valeur: &T) -> T {
    let mut nue = valeur.clone();
    let (revision, le) = nue.ecriture();
    (*revision, *le) = (0, String::new());
    nue
}

/// L'empreinte de ce que l'utilisateur a décidé. Annuler rend le même état sous un autre numéro.
pub(crate) fn trace<T: Rangee>(valeur: &T) -> Result<String, Erreur> {
    let mut nue = sans_ecriture(valeur);
    nue.oublier_le_reste();
    serde_json::to_vec(&nue).map(|o| empreinte(&o)).map_err(|e| disque(e.into()))
}

/// La fiche à écrire. `base` : celle qu'on avait lue ; `sur_disque` : celle qui vient d'être relue.
pub(crate) fn reposer<T: Rangee>(base: Option<&T>, voulue: &T, sur_disque: Option<&T>) -> Result<T, Erreur> {
    if sur_disque.is_some_and(|d| d.version() > T::VERSION) {
        return Err(trop_recent());
    }
    let mut rendue = match (base, sur_disque) {
        (Some(base), Some(sur_disque)) if base != sur_disque => {
            let en_valeur = |f: &T| serde_json::to_value(sans_ecriture(f)).map_err(|e| disque(e.into()));
            let fusion = fusionner(&en_valeur(base)?, &en_valeur(voulue)?, &en_valeur(sur_disque)?).ok_or_else(change_ailleurs)?;
            let mut reunie: T = serde_json::from_value(fusion).map_err(|_| change_ailleurs())?;
            reunie.ranger();
            reunie
        }
        // Effacée ou réapparue ailleurs.
        (Some(_), None) | (None, Some(_)) => return Err(change_ailleurs()),
        _ => voulue.clone(),
    };
    let numero = |valeur: &T| *valeur.clone().ecriture().0;
    let suivant = numero(sur_disque.unwrap_or(voulue)).saturating_add(1);
    let (revision, le) = rendue.ecriture();
    (*revision, *le) = (suivant, maintenant());
    // Réunir deux ordinateurs peut dépasser ce qu'aucun n'aurait écrit seul : ce qui ne se relirait pas ne s'écrit pas.
    rendue.verifier()?;
    Ok(rendue)
}
