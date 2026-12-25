//! Montrer l'historique, et défaire une action si rien n'a changé depuis.
use super::{appliquer, chemin, trace_atelier, Changement, Defaire, Entree, VERSION_ENTREE};
use crate::atelier::{lire_fiche_atelier, Atelier};
use crate::chemins::{lire_morceau, morceau, poids, Sorte};
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{change_ailleurs, disque, ranger_plus_tard, refus};
use crate::etat::Sources;
use crate::fiches;
use crate::reperes::empreinte;
use crate::textes::{self, versions};
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTION_OCTETS, FICHES_OCTETS, HISTORIQUE_OCTETS, NOM_CARACTERES, TEXTE_OCTETS, VIDEOS_MAX};
use regie_formats::{ActionPassee, CodeErreur, Erreur, Id};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Une action de Régie se montre en une ligne, et touche au plus toutes les vidéos et `atelier.json`.
fn de_regie(entree: &Entree) -> bool {
    [&entree.quoi, &entree.le].iter().all(|t| t.chars().count() <= NOM_CARACTERES) && entree.defaire.len() <= VIDEOS_MAX + 1
}

/// Une entrée illisible ou d'une version plus récente est passée : on ne sait pas la défaire.
pub(super) fn entree(atelier: &Atelier, id: &Id) -> Option<Entree> {
    let octets = lire_morceau(&atelier.racine, &chemin(id), ACTION_OCTETS).ok()??;
    serde_json::from_slice::<Entree>(&octets).ok().filter(|e| e.version <= VERSION_ENTREE && de_regie(e))
}

/// La plus récente d'abord, lues une à une, `max` octets en tout. Elle-même n'y compte pas : une action sur des milliers
/// de vidéos pèse des centaines de Mo et doit s'annuler. Après elle, on s'arrête à la première qui n'y tient plus.
/// Des entrées illisibles devant elle comptent, sinon chacune en ferait lire autant.
fn entrees(atelier: &Atelier, max: u64) -> Result<impl Iterator<Item = Entree> + '_, Erreur> {
    let ids = fiches::ids(&atelier.racine, "historique", ".json")?;
    let (mut reste, mut trouvee) = (max, false);
    let suivantes = ids.into_iter().rev().take(ACTIONS_ANNULABLES).map_while(move |id| {
        let octets = poids(&atelier.racine, &chemin(&id)).unwrap_or(0);
        if octets > reste && (trouvee || reste == 0) {
            return None;
        }
        let lue = entree(atelier, &id);
        if trouvee || lue.is_none() {
            reste = reste.saturating_sub(octets);
        }
        trouvee |= lue.is_some();
        Some(lue)
    });
    Ok(suivantes.flatten())
}

/// Le texte de l'utilisateur visé et son contenu, s'il est toujours dans l'état laissé par l'action.
fn intact(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str, apres: &str, relu: &mut Relu) -> Option<(PathBuf, Vec<u8>)> {
    let (fichier, octets) = if relu.reste > 0 { textes::ouvrir(atelier, sources, video, relatif).ok()? } else { return None };
    relu.reste = relu.reste.saturating_sub(octets.len() as u64);
    (empreinte(&octets) == apres).then_some((fichier, octets))
}

/// Un texte créé par Régie naît vide. Quoi que dise l'entrée, qui peut être forgée, on n'efface qu'un texte vide.
fn encore_vide(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str, relu: &mut Relu) -> Option<PathBuf> {
    intact(atelier, sources, video, relatif, &empreinte(b""), relu).map(|(fichier, _)| fichier)
}

/// Le texte d'avant l'action.
fn ancienne(atelier: &Atelier, video: &Id, chemin: &str, version: &Id) -> Result<Vec<u8>, Erreur> {
    lire_morceau(&atelier.racine, &versions::fichier(video, chemin, version), TEXTE_OCTETS as u64)?.ok_or_else(change_ailleurs)
}

/// Ce que les actions déjà regardées ont fait relire : cent actions sur les mêmes trois cents vidéos ne les lisent qu'une fois.
struct Relu {
    /// Ce qu'on peut encore relire. Au-delà, une action plus ancienne attend que celles d'après soient annulées.
    reste: u64,
    /// `None` : illisible, donc jamais annulable.
    fiches: BTreeMap<Id, Option<Option<String>>>,
    atelier: Option<Option<String>>,
}

impl Relu {
    /// Toutes les fiches y tiennent : une seule action a pu les changer toutes.
    fn rien() -> Self {
        Self { reste: FICHES_OCTETS, fiches: BTreeMap::new(), atelier: None }
    }

    fn fiche(&mut self, atelier: &Atelier, id: &Id) -> Option<&Option<String>> {
        let Self { reste, fiches, .. } = self;
        let relire = || fiches::lire_encore(&atelier.racine, id, reste).ok()?.as_ref().map(fiches::trace).transpose().ok();
        fiches.entry(id.clone()).or_insert_with(relire).as_ref()
    }

    fn atelier(&mut self, atelier: &Atelier) -> Option<&String> {
        let relire = || lire_fiche_atelier(&atelier.racine).and_then(|f| trace_atelier(&f)).ok();
        self.atelier.get_or_insert_with(relire).as_ref()
    }
}

fn annulable(atelier: &Atelier, sources: &Sources, entree: &Entree, relu: &mut Relu) -> bool {
    // Hors des fiches, chaque morceau relit un fichier entier. Une action de Régie n'en a qu'un ; une entrée forgée, sans fin.
    let un_au_plus = entree.defaire.iter().filter(|d| !matches!(d, Defaire::Fiche { .. })).nth(1).is_none();
    un_au_plus && entree.defaire.iter().all(|d| match d {
        Defaire::Fiche { id, apres, .. } => relu.fiche(atelier, id) == Some(apres),
        Defaire::Atelier { apres, .. } => relu.atelier(atelier) == Some(apres),
        Defaire::Texte { video, chemin, version, apres } => {
            let version = versions::fichier(video, chemin, version);
            poids(&atelier.racine, &version).is_some_and(|octets| octets <= TEXTE_OCTETS as u64) && intact(atelier, sources, video, chemin, apres, relu).is_some()
        }
        Defaire::Cree { video, chemin, .. } => encore_vide(atelier, sources, video, chemin, relu).is_some(),
    })
}

fn passee(entree: &Entree, annulable: bool) -> ActionPassee {
    ActionPassee { id: entree.id.clone(), le: entree.le.clone(), quoi: entree.quoi.clone(), video: entree.video.clone(), par: entree.par, annulable, annulee: false }
}

pub(crate) fn liste(atelier: &Atelier, sources: &Sources) -> Result<Vec<ActionPassee>, Erreur> {
    let mut relu = Relu::rien();
    Ok(entrees(atelier, HISTORIQUE_OCTETS)?.map(|e| passee(&e, annulable(atelier, sources, &e, &mut relu))).collect())
}

pub(crate) fn annuler(atelier: &mut Atelier, sources: &Sources, action: Option<Id>) -> Result<ActionPassee, Erreur> {
    super::terminer(atelier)?;
    let entree = entrees(atelier, HISTORIQUE_OCTETS)?.find(|e| action.as_ref().is_none_or(|a| *a == e.id));
    let entree = entree.ok_or_else(|| refus(CodeErreur::Introuvable, "Il n'y a plus rien à annuler."))?;
    if !annulable(atelier, sources, &entree, &mut Relu::rien()) {
        return Err(change_ailleurs());
    }
    let relu = &mut Relu::rien();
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
                let (fichier, actuel) = intact(atelier, sources, video, chemin, apres, relu).ok_or_else(change_ailleurs)?;
                a_rendre.push((video, chemin, version, fichier, actuel, ancienne(atelier, video, chemin, version)?));
            }
            Defaire::Cree { video, chemin, .. } => a_effacer.push(encore_vide(atelier, sources, video, chemin, relu).ok_or_else(change_ailleurs)?),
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
        ranger_plus_tard(versions::borner(atelier, video, chemin, Some(version)));
    }
    Ok(rendue)
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::atelier::choisir;
    use std::fs::write;

    #[test]
    fn la_plus_recente_action_se_montre_quoi_qu_elle_pese_et_les_autres_dans_la_limite() {
        let dossier = tempfile::tempdir().unwrap();
        let atelier = choisir(&dossier.path().join("Regie"), dossier.path(), regie_formats::Modele::Vide).unwrap();
        std::fs::create_dir(atelier.racine.join("historique")).unwrap();
        let poser = |nom: &str, version: u32, octets: usize| {
            let id = Id::try_from(nom.to_owned()).unwrap();
            let texte = super::super::json(&Entree { version, id: id.clone(), ..Entree::nouvelle("Titre changé", None, Vec::new()) }).unwrap();
            write(atelier.racine.join(chemin(&id)), format!("{texte:octets$}")).unwrap();
        };
        let montrees = |max: u64| entrees(&atelier, max).unwrap().map(|e| e.id.to_string()).collect::<Vec<_>>().concat();
        for nom in ["a", "b", "c"] {
            poser(nom, VERSION_ENTREE, 1_000);
        }
        poser("d", VERSION_ENTREE, 9_000);
        assert_eq!([montrees(3_100), montrees(2_100), montrees(1)], ["dcba", "dcb", "d"]);
        // Devant elle, une entrée que cette version ne sait pas lire compte à sa place.
        poser("e", VERSION_ENTREE + 1, 1_000);
        assert_eq!([montrees(3_100), montrees(1)], ["dcb", ""]);
    }
}
