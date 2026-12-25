//! Inscrire une action annulable : la seule porte qui modifie les fiches et `atelier.json`.
mod annuler;
mod intention;

pub(crate) use annuler::{annuler, liste};
pub(crate) use intention::{en_suspens, est_une_intention, terminer};

use crate::atelier::{self, lire_fiche_atelier, Atelier, PRINCIPAL};
use crate::chemins::{morceau, poids, Sorte};
use crate::erreurs::{change_ailleurs, disque, refus, trop_recent};
use crate::fiches;
use crate::fusion::fusionner;
use crate::horloge::{id_date, maintenant};
use crate::reperes::empreinte;
use intention::{Ecriture, Intention};
use regie_formats::bornes::{FICHES_OCTETS, VIDEOS_MAX};
use regie_formats::{Auteur, CodeErreur, Erreur, Fiche, FicheAtelier, Id, VERSION_ATELIER, VERSION_FICHE};
use serde::{Deserialize, Serialize};

pub(crate) const VERSION_ENTREE: u32 = 1;

/// Ce qu'une action veut changer dans l'atelier.
pub(crate) enum Changement {
    /// `None` : la fiche est retirée.
    Fiche(Id, Option<Box<Fiche>>),
    Atelier(Box<FicheAtelier>),
}

/// De quoi défaire : l'état d'avant, et l'empreinte de l'état d'après.
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum Defaire {
    Fiche { id: Id, avant: Option<Box<Fiche>>, apres: Option<String> },
    Atelier { avant: Box<FicheAtelier>, apres: String },
    /// Un texte de l'utilisateur ; `version` garde ses octets d'avant.
    Texte { video: Id, chemin: String, version: Id, apres: String },
    /// Un texte vide que Régie vient de créer.
    Cree { video: Id, chemin: String, apres: String },
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Entree {
    pub version: u32,
    pub id: Id,
    pub le: String,
    pub quoi: String,
    pub video: Option<Id>,
    #[serde(default)]
    pub par: Auteur,
    pub defaire: Vec<Defaire>,
}

impl Entree {
    pub(crate) fn nouvelle(quoi: impl Into<String>, video: Option<Id>, defaire: Vec<Defaire>) -> Self {
        Self { version: VERSION_ENTREE, id: id_date(), le: maintenant(), quoi: quoi.into(), video, par: Auteur::Utilisateur, defaire }
    }
}

pub(crate) fn chemin(id: &Id) -> String {
    format!("historique/{id}.json")
}

fn json<T: Serialize>(valeur: &T) -> Result<String, Erreur> {
    serde_json::to_string_pretty(valeur).map_err(|e| disque(e.into()))
}

pub(crate) fn trace_atelier(fiche: &FicheAtelier) -> Result<String, Erreur> {
    json(&FicheAtelier { revision: 0, ..fiche.clone() }).map(|t| empreinte(t.as_bytes()))
}

/// Relit ce qui est sur le disque, repose le changement dessus, puis écrit le tout ou rien.
/// `deja` : des choses à défaire en plus (fichiers créés). `retirer` : l'entrée qu'on est en train d'annuler.
fn appliquer(atelier: &mut Atelier, changements: Vec<Changement>, mut entree: Option<Entree>, retirer: Option<Id>) -> Result<(), Erreur> {
    if atelier.fiche.version > VERSION_ATELIER {
        return Err(trop_recent());
    }
    let mut ecritures = Vec::new();
    let mut fiches_apres = Vec::new();
    let mut atelier_apres = None;
    let mut defaire = Vec::new();
    let (mut octets, mut videos) = (atelier.fiches.octets, atelier.fiches.par_id.len());
    for changement in changements {
        match changement {
            Changement::Fiche(id, voulue) => {
                let sur_disque = fiches::lire(&atelier.racine, &id)?;
                if sur_disque.as_ref().is_some_and(|f| f.version > VERSION_FICHE) {
                    return Err(trop_recent());
                }
                let base = atelier.fiches.par_id.get(&id);
                let connue = base.is_some();
                let apres = match &voulue {
                    Some(voulue) => Some(fiches::reposer(base, voulue, sur_disque.as_ref()).inspect_err(|_| rafraichir(&mut atelier.fiches, &id, sur_disque.clone()))?),
                    // On ne retire pas une fiche qu'on n'a pas vue dans son état actuel.
                    None if base != sur_disque.as_ref() => {
                        rafraichir(&mut atelier.fiches, &id, sur_disque);
                        return Err(change_ailleurs());
                    }
                    None => None,
                };
                let trace = apres.as_ref().map(fiches::trace).transpose()?;
                let (fichier, texte) = (fiches::chemin(&id), apres.as_ref().map(json).transpose()?);
                octets += texte.as_ref().map_or(0, |t| t.len() as u64);
                octets = octets.saturating_sub(poids(&atelier.racine, &fichier).unwrap_or(0));
                videos = (videos + usize::from(apres.is_some())).saturating_sub(usize::from(connue));
                ecritures.push(Ecriture::new(&atelier.racine, fichier, texte)?);
                defaire.push(Defaire::Fiche { id: id.clone(), avant: sur_disque.map(Box::new), apres: trace });
                fiches_apres.push((id, apres));
            }
            Changement::Atelier(voulu) => {
                let sur_disque = lire_fiche_atelier(&atelier.racine)?;
                if sur_disque.version > VERSION_ATELIER {
                    return Err(trop_recent());
                }
                let apres = reposer_atelier(&atelier.fiche, &voulu, &sur_disque).inspect_err(|_| atelier.fiche = sur_disque.clone())?;
                ecritures.push(Ecriture::new(&atelier.racine, PRINCIPAL.into(), Some(atelier::en_texte(&apres)?))?);
                defaire.push(Defaire::Atelier { apres: trace_atelier(&apres)?, avant: Box::new(sur_disque) });
                atelier_apres = Some(apres);
            }
        }
    }
    // Au-delà, elles ne se rechargeraient plus toutes.
    if octets > FICHES_OCTETS {
        return Err(refus(CodeErreur::Plein, "Tes vidéos ont trop de retours en tout. Supprime ceux qui sont clos, puis recommence."));
    }
    // Seulement si l'action en ajoute : un atelier déjà trop plein doit pouvoir se vider.
    if videos > VIDEOS_MAX && videos > atelier.fiches.par_id.len() {
        return Err(refus(CodeErreur::Plein, &format!("Régie suit {VIDEOS_MAX} vidéos au plus, et il y en aurait davantage. Annule d'abord ce qui en a ajouté depuis, puis recommence.")));
    }
    if let Some(entree) = &mut entree {
        defaire.append(&mut entree.defaire);
        entree.defaire = defaire;
    }
    intention::executer(atelier, Intention::new(ecritures, entree, retirer)?)?;
    if let Some(fiche) = atelier_apres {
        atelier.fiche = fiche;
    }
    atelier.fiches.octets = octets;
    for (id, fiche) in fiches_apres {
        rafraichir(&mut atelier.fiches, &id, fiche);
    }
    Ok(())
}

fn reposer_atelier(base: &FicheAtelier, voulue: &FicheAtelier, sur_disque: &FicheAtelier) -> Result<FicheAtelier, Erreur> {
    let en_valeur = |f: &FicheAtelier| serde_json::to_value(FicheAtelier { revision: 0, ..f.clone() }).map_err(|e| disque(e.into()));
    let fusion = fusionner(&en_valeur(base)?, &en_valeur(voulue)?, &en_valeur(sur_disque)?).ok_or_else(change_ailleurs)?;
    let rendue: FicheAtelier = serde_json::from_value(fusion).map_err(|_| change_ailleurs())?;
    Ok(FicheAtelier { revision: sur_disque.revision.saturating_add(1), ..rendue })
}

fn rafraichir(fiches: &mut fiches::Fiches, id: &Id, fiche: Option<Fiche>) {
    match fiche {
        Some(fiche) => fiches.par_id.insert(id.clone(), fiche),
        None => fiches.par_id.remove(id),
    };
}

/// Une action annulable. Rend son identifiant.
pub(crate) fn inscrire(atelier: &mut Atelier, entree: Entree, changements: Vec<Changement>) -> Result<Id, Erreur> {
    let id = entree.id.clone();
    appliquer(atelier, changements, Some(entree), None)?;
    Ok(id)
}

/// Un repère relu n'est pas un geste de l'utilisateur : écrit par la même porte, sans rien à annuler.
pub(crate) fn noter_reperes(atelier: &mut Atelier, changements: Vec<Changement>) -> Result<(), Erreur> {
    appliquer(atelier, changements, None, None)
}

pub(crate) fn derniere(atelier: &Atelier) -> Result<Option<Entree>, Erreur> {
    Ok(fiches::ids(&atelier.racine, "historique", ".json")?.last().and_then(|id| annuler::entree(atelier, id)))
}

pub(crate) fn reecrire(atelier: &Atelier, entree: &Entree) -> Result<(), Erreur> {
    crate::ecriture::ecrire(&morceau(&atelier.racine, &chemin(&entree.id), Sorte::Fichier)?, json(entree)?.as_bytes()).map_err(disque)
}
