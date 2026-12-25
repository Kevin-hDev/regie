//! Lire les actions passées et les montrer, sans qu'une entrée forgée fasse lire l'atelier sans fin.
use super::dossiers::{lieux, Lieu};
use super::verifier::{annulable, Relu};
use super::{Entree, VERSION_ENTREE};
use crate::atelier::Atelier;
use crate::chemins::{lire_morceau, poids};
use crate::etat::Sources;
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTION_OCTETS, ELEMENTS_MAX, HISTORIQUE_OCTETS, IDEES_MAX, NOM_CARACTERES, VIDEOS_MAX};
use regie_formats::{ActionPassee, Erreur, Id};
use std::path::Path;

/// Une action de Régie se montre en une ligne, et touche au plus toutes les vidéos, toute la bibliothèque, toutes les idées et `atelier.json`.
fn de_regie(entree: &Entree) -> bool {
    [&entree.quoi, &entree.le].iter().all(|t| t.chars().count() <= NOM_CARACTERES) && entree.defaire.len() <= VIDEOS_MAX + ELEMENTS_MAX + IDEES_MAX + 1
}

/// `None` : illisible, d'une version plus récente, ou pas à sa place. On ne sait pas la défaire.
pub(super) fn entree(atelier: &Path, lieu: &Lieu) -> Option<Entree> {
    let octets = lire_morceau(atelier, &lieu.chemin(), ACTION_OCTETS).ok()??;
    serde_json::from_slice::<Entree>(&octets).ok().filter(|e| e.version <= VERSION_ENTREE && de_regie(e) && Lieu::de(e) == *lieu)
}

/// Dans l'ordre de `lieux`, lues une à une, `max` octets en tout. La première n'y compte pas : une action sur des milliers
/// de vidéos pèse des centaines de Mo et doit s'annuler. Après elle, on s'arrête à la première qui n'y tient plus.
/// Des entrées illisibles devant elle comptent, sinon chacune en ferait lire autant.
pub(super) fn entrees<'a>(atelier: &'a Path, lieux: impl Iterator<Item = Lieu> + 'a, max: u64) -> impl Iterator<Item = (Lieu, Entree)> + 'a {
    let (mut reste, mut trouvee) = (max, false);
    let suivantes = lieux.map_while(move |lieu| {
        let octets = poids(atelier, &lieu.chemin()).unwrap_or(0);
        if octets > reste && (trouvee || reste == 0) {
            return None;
        }
        let lue = entree(atelier, &lieu);
        if trouvee || lue.is_none() {
            reste = reste.saturating_sub(octets);
        }
        trouvee |= lue.is_some();
        Some(lue.map(|entree| (lieu, entree)))
    });
    suivantes.flatten()
}

pub(super) fn passee(entree: &Entree, annulable: bool) -> ActionPassee {
    ActionPassee { id: entree.id.clone(), le: entree.le.clone(), quoi: entree.quoi.clone(), video: entree.video.clone(), par: entree.par, annulable, annulee: entree.annulee.is_some() }
}

/// Celles d'une vidéo, ou toutes ; la plus récente d'abord.
pub(crate) fn liste(atelier: &Atelier, sources: &Sources, video: Option<&Id>) -> Result<Vec<ActionPassee>, Erreur> {
    let mut relu = Relu::rien();
    let lieux = lieux(&atelier.racine, video)?.into_iter().take(ACTIONS_ANNULABLES);
    Ok(entrees(&atelier.racine, lieux, HISTORIQUE_OCTETS).map(|(_, e)| passee(&e, annulable(atelier, sources, &e, &mut relu))).collect())
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::fs::write;

    #[test]
    fn la_plus_recente_action_se_montre_quoi_qu_elle_pese_et_les_autres_dans_la_limite() {
        let dossier = tempfile::tempdir().unwrap();
        let atelier = dossier.path();
        std::fs::create_dir(atelier.join("historique")).unwrap();
        let poser = |nom: &str, version: u32, octets: usize| {
            let entree = Entree { version, id: Id::try_from(nom.to_owned()).unwrap(), ..Entree::nouvelle("Titre changé", None, Vec::new()) };
            let texte = super::super::json(&entree).unwrap();
            write(atelier.join(Lieu::de(&entree).chemin()), format!("{texte:octets$}")).unwrap();
        };
        let montrees = |max: u64| entrees(atelier, lieux(atelier, None).unwrap().into_iter(), max).map(|(_, e)| e.id.to_string()).collect::<Vec<_>>().concat();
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
