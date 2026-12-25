//! Montrer l'historique, et défaire une action si rien n'a changé depuis.
use super::{appliquer, chemin, trace_atelier, Changement, Defaire, Entree, VERSION_ENTREE};
use crate::atelier::{lire_fiche_atelier, Atelier};
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{change_ailleurs, disque, refus};
use crate::etat::Sources;
use crate::fiches::{self, noms};
use crate::reperes::empreinte;
use crate::textes::versions;
use regie_formats::{ActionPassee, CodeErreur, Erreur, Id};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// Une entrée illisible ou d'une version plus récente est passée : on ne sait pas la défaire.
pub(super) fn entree(atelier: &Atelier, nom: &str) -> Option<Entree> {
    let octets = fs::read(atelier.racine.join("historique").join(nom)).ok()?;
    serde_json::from_slice::<Entree>(&octets).ok().filter(|e| e.version <= VERSION_ENTREE)
}

/// La plus récente d'abord.
fn entrees(atelier: &Atelier) -> Result<Vec<Entree>, Erreur> {
    Ok(noms(&atelier.racine.join("historique"))?.iter().rev().filter_map(|nom| entree(atelier, nom)).collect())
}

/// Le texte de l'utilisateur visé, s'il est toujours dans l'état laissé par l'action.
fn intact(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str, apres: &str) -> Option<PathBuf> {
    let fichier = sources.fichier(atelier.video(video).ok()?, relatif).ok()?;
    (empreinte(&fs::read(&fichier).ok()?) == apres).then_some(fichier)
}

/// Les fiches déjà relues sur le disque : cent actions sur les mêmes trois cents vidéos ne les lisent qu'une fois.
/// `None` : illisible, donc jamais annulable.
type DejaLues = BTreeMap<Id, Option<Option<String>>>;

fn trace_sur_disque(atelier: &Atelier, id: &Id) -> Option<Option<String>> {
    let fiche = fiches::lire(&atelier.racine.join(fiches::chemin(id))).ok()?;
    fiche.as_ref().map(fiches::trace).transpose().ok()
}

fn annulable(atelier: &Atelier, sources: &Sources, entree: &Entree, lues: &mut DejaLues) -> bool {
    entree.defaire.iter().all(|d| match d {
        Defaire::Fiche { id, apres, .. } => lues.entry(id.clone()).or_insert_with(|| trace_sur_disque(atelier, id)).as_ref() == Some(apres),
        Defaire::Atelier { apres, .. } => lire_fiche_atelier(&atelier.racine).and_then(|f| trace_atelier(&f)).is_ok_and(|t| t == *apres),
        Defaire::Texte { video, chemin, version, apres } => intact(atelier, sources, video, chemin, apres).is_some() && versions::fichier(atelier, video, chemin, version).is_file(),
        Defaire::Cree { video, chemin, apres } => intact(atelier, sources, video, chemin, apres).is_some(),
    })
}

fn passee(entree: &Entree, annulable: bool) -> ActionPassee {
    ActionPassee { id: entree.id.clone(), le: entree.le.clone(), quoi: entree.quoi.clone(), video: entree.video.clone(), par: entree.par, annulable }
}

pub(crate) fn liste(atelier: &Atelier, sources: &Sources) -> Result<Vec<ActionPassee>, Erreur> {
    let mut lues = DejaLues::new();
    Ok(entrees(atelier)?.iter().map(|e| passee(e, annulable(atelier, sources, e, &mut lues))).collect())
}

pub(crate) fn annuler(atelier: &mut Atelier, sources: &Sources, action: Option<Id>) -> Result<ActionPassee, Erreur> {
    super::terminer(atelier)?;
    let entree = entrees(atelier)?.into_iter().find(|e| action.as_ref().is_none_or(|a| *a == e.id));
    let entree = entree.ok_or_else(|| refus(CodeErreur::Introuvable, "Il n'y a plus rien à annuler."))?;
    if !annulable(atelier, sources, &entree, &mut DejaLues::new()) {
        return Err(change_ailleurs());
    }
    let mut changements = Vec::new();
    // Les fiches et l'atelier reviennent par la même porte que les autres écritures.
    for morceau in &entree.defaire {
        match morceau {
            Defaire::Fiche { id, avant, .. } => {
                // La mémoire peut être en retard sur le disque, qui vient d'être vérifié.
                match fiches::lire(&atelier.racine.join(fiches::chemin(id)))? {
                    Some(actuelle) => atelier.fiches.par_id.insert(id.clone(), actuelle),
                    None => atelier.fiches.par_id.remove(id),
                };
                changements.push(Changement::Fiche(id.clone(), avant.clone()));
            }
            Defaire::Atelier { avant, .. } => {
                atelier.fiche = lire_fiche_atelier(&atelier.racine)?;
                changements.push(Changement::Atelier(avant.clone()));
            }
            Defaire::Texte { video, chemin, version, apres } => {
                let fichier = intact(atelier, sources, video, chemin, apres).ok_or_else(change_ailleurs)?;
                let avant = fs::read(versions::fichier(atelier, video, chemin, version)).map_err(disque)?;
                ecrire(&fichier, &avant).map_err(disque)?;
            }
            Defaire::Cree { video, chemin, apres } => {
                let fichier = intact(atelier, sources, video, chemin, apres).ok_or_else(change_ailleurs)?;
                effacer(&fichier).map_err(disque)?;
            }
        }
    }
    let rendue = passee(&entree, false);
    if changements.is_empty() {
        effacer(&atelier.racine.join(chemin(&entree.id))).map_err(disque)?;
    } else {
        appliquer(atelier, changements, None, Some(entree.id))?;
    }
    Ok(rendue)
}
