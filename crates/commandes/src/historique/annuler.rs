//! Montrer l'historique, et défaire une action si rien n'a changé depuis.
use super::{appliquer, chemin, trace_atelier, Changement, Defaire, Entree, VERSION_ENTREE};
use crate::atelier::{lire_fiche_atelier, Atelier};
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{change_ailleurs, disque, refus};
use crate::etat::Sources;
use crate::fiches;
use crate::reperes::empreinte;
use crate::textes::{self, versions};
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTION_OCTETS, TEXTE_OCTETS};
use regie_formats::{ActionPassee, CodeErreur, Erreur, Id};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Une entrée illisible ou d'une version plus récente est passée : on ne sait pas la défaire.
pub(super) fn entree(atelier: &Atelier, id: &Id) -> Option<Entree> {
    let octets = lire_morceau(&atelier.racine, &chemin(id), ACTION_OCTETS).ok()??;
    serde_json::from_slice::<Entree>(&octets).ok().filter(|e| e.version <= VERSION_ENTREE)
}

/// La plus récente d'abord, lues une à une.
fn entrees(atelier: &Atelier) -> Result<impl Iterator<Item = Entree> + '_, Erreur> {
    let ids = fiches::ids(&atelier.racine, "historique", ".json")?;
    Ok(ids.into_iter().rev().take(ACTIONS_ANNULABLES).filter_map(|id| entree(atelier, &id)))
}

/// Le texte de l'utilisateur visé et son contenu, s'il est toujours dans l'état laissé par l'action.
fn intact(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str, apres: &str) -> Option<(PathBuf, Vec<u8>)> {
    textes::ouvrir(atelier, sources, video, relatif).ok().filter(|(_, octets)| empreinte(octets) == apres)
}

/// Un texte créé par Régie naît vide. Quoi que dise l'entrée, qui peut être forgée, on n'efface qu'un texte vide.
fn encore_vide(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str) -> Option<PathBuf> {
    intact(atelier, sources, video, relatif, &empreinte(b"")).map(|(fichier, _)| fichier)
}

/// Le texte d'avant l'action.
fn ancienne(atelier: &Atelier, video: &Id, chemin: &str, version: &Id) -> Result<Vec<u8>, Erreur> {
    lire_morceau(&atelier.racine, &versions::fichier(video, chemin, version), TEXTE_OCTETS as u64)?.ok_or_else(change_ailleurs)
}

/// Les fiches déjà relues sur le disque : cent actions sur les mêmes trois cents vidéos ne les lisent qu'une fois.
/// `None` : illisible, donc jamais annulable.
type DejaLues = BTreeMap<Id, Option<Option<String>>>;

fn trace_sur_disque(atelier: &Atelier, id: &Id) -> Option<Option<String>> {
    let fiche = fiches::lire(&atelier.racine, id).ok()?;
    fiche.as_ref().map(fiches::trace).transpose().ok()
}

fn annulable(atelier: &Atelier, sources: &Sources, entree: &Entree, lues: &mut DejaLues) -> bool {
    // Hors des fiches, chaque morceau relit un fichier entier. Une action de Régie n'en a qu'un ; une entrée forgée, sans fin.
    let un_au_plus = entree.defaire.iter().filter(|d| !matches!(d, Defaire::Fiche { .. })).nth(1).is_none();
    un_au_plus && entree.defaire.iter().all(|d| match d {
        Defaire::Fiche { id, apres, .. } => lues.entry(id.clone()).or_insert_with(|| trace_sur_disque(atelier, id)).as_ref() == Some(apres),
        Defaire::Atelier { apres, .. } => lire_fiche_atelier(&atelier.racine).and_then(|f| trace_atelier(&f)).is_ok_and(|t| t == *apres),
        Defaire::Texte { video, chemin, version, apres } => intact(atelier, sources, video, chemin, apres).is_some() && ancienne(atelier, video, chemin, version).is_ok(),
        Defaire::Cree { video, chemin, .. } => encore_vide(atelier, sources, video, chemin).is_some(),
    })
}

fn passee(entree: &Entree, annulable: bool) -> ActionPassee {
    ActionPassee { id: entree.id.clone(), le: entree.le.clone(), quoi: entree.quoi.clone(), video: entree.video.clone(), par: entree.par, annulable }
}

pub(crate) fn liste(atelier: &Atelier, sources: &Sources) -> Result<Vec<ActionPassee>, Erreur> {
    let mut lues = DejaLues::new();
    Ok(entrees(atelier)?.map(|e| passee(&e, annulable(atelier, sources, &e, &mut lues))).collect())
}

pub(crate) fn annuler(atelier: &mut Atelier, sources: &Sources, action: Option<Id>) -> Result<ActionPassee, Erreur> {
    super::terminer(atelier)?;
    let entree = entrees(atelier)?.find(|e| action.as_ref().is_none_or(|a| *a == e.id));
    let entree = entree.ok_or_else(|| refus(CodeErreur::Introuvable, "Il n'y a plus rien à annuler."))?;
    if !annulable(atelier, sources, &entree, &mut DejaLues::new()) {
        return Err(change_ailleurs());
    }
    let (mut changements, mut a_rendre, mut a_effacer) = (Vec::new(), Vec::new(), Vec::new());
    // Tout est lu et vérifié avant la première écriture. Les fiches et l'atelier reviennent par la même porte que les autres écritures.
    for morceau in &entree.defaire {
        match morceau {
            Defaire::Fiche { id, avant, .. } => {
                // La mémoire peut être en retard sur le disque, qui vient d'être vérifié.
                match fiches::lire(&atelier.racine, id)? {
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
                let (fichier, actuel) = intact(atelier, sources, video, chemin, apres).ok_or_else(change_ailleurs)?;
                a_rendre.push((video, chemin, version, fichier, actuel, ancienne(atelier, video, chemin, version)?));
            }
            Defaire::Cree { video, chemin, .. } => a_effacer.push(encore_vide(atelier, sources, video, chemin).ok_or_else(change_ailleurs)?),
        }
    }
    for (video, chemin, _, fichier, actuel, avant) in &a_rendre {
        versions::garder(atelier, video, chemin, actuel)?;
        ecrire(fichier, avant).map_err(disque)?;
    }
    let rendue = passee(&entree, false);
    if changements.is_empty() {
        effacer(&morceau(&atelier.racine, &chemin(&entree.id), Sorte::Fichier)?).map_err(disque)?;
    } else {
        appliquer(atelier, changements, None, Some(entree.id.clone()))?;
    }
    // Après les fiches : coupé ici, il reste un texte vide, jamais une fiche qui désigne un fichier disparu.
    for fichier in &a_effacer {
        effacer(fichier).map_err(disque)?;
    }
    for (video, chemin, version, ..) in &a_rendre {
        versions::borner(atelier, video, chemin, Some(version))?;
    }
    Ok(rendue)
}
