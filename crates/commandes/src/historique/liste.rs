//! Lire les actions passées et les montrer, sans qu'une entrée forgée fasse lire l'atelier sans fin.
use regie_langues::dit;
use super::dossiers::{lieux, Lieu};
use super::places::gardees;
use super::verifier::{annulable, Relu};
use super::{Entree, VERSION_ENTREE};
use crate::atelier::Atelier;
use crate::auteur::Lot;
use crate::chemins::{lire_morceau, poids};
use crate::etat::Sources;
use regie_formats::bornes::{ACTION_OCTETS, ACTION_VALEURS, ELEMENTS_MAX, HISTORIQUE_OCTETS, IDEES_MAX, NOM_CARACTERES, VIDEOS_MAX};
use regie_formats::{ActionPassee, Erreur, Id};
use std::path::Path;

/// Une action de Régie se montre en une ligne, et touche au plus toutes les vidéos, toute la bibliothèque, toutes les idées et `atelier.json`.
fn de_regie(entree: &Entree) -> bool {
    let lot = entree.lot.as_ref().map(|lot| &lot.nom);
    [&entree.quoi, &entree.le].into_iter().chain(lot).all(|t| t.chars().count() <= NOM_CARACTERES) && entree.defaire.len() <= VIDEOS_MAX + ELEMENTS_MAX + IDEES_MAX + 1
}

/// Compté avant de les lire : après, elles sont déjà en mémoire.
fn trop_de_valeurs(octets: &[u8]) -> bool {
    octets.len() > ACTION_VALEURS && octets.iter().filter(|o| matches!(o, b',' | b'[' | b'{')).count() > ACTION_VALEURS
}

/// `None` : illisible, d'une version plus récente, ou pas à sa place. On ne sait pas la défaire.
pub(super) fn entree(atelier: &Path, lieu: &Lieu) -> Option<Entree> {
    let octets = lire_morceau(atelier, &lieu.chemin(), ACTION_OCTETS).ok()?.filter(|octets| !trop_de_valeurs(octets))?;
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

/// Combien de ces actions un seul geste peut lire : `max` octets en tout. Au-delà d'`ACTION_OCTETS`, une action ne se lit pas : elle ne compte pas.
pub(super) fn lisibles<'a>(atelier: &Path, lieux: impl Iterator<Item = &'a Lieu>, max: u64) -> usize {
    let mut reste = Some(max);
    let mut tient = |lieu: &Lieu| {
        let octets = poids(atelier, &lieu.chemin()).filter(|octets| *octets <= ACTION_OCTETS).unwrap_or(0);
        reste = reste.and_then(|r| r.checked_sub(octets));
        reste.is_some()
    };
    lieux.take_while(|lieu| tient(lieu)).count()
}

pub(super) fn passee(entree: &Entree, annulable: bool) -> ActionPassee {
    ActionPassee { id: entree.id.clone(), le: entree.le.clone(), quoi: entree.quoi.clone(), video: entree.video.clone(), par: entree.par, annulable, annulee: entree.annulee.is_some() }
}

/// Celles d'un lot, sur une ligne. Elle s'annule sous l'identifiant du lot. `None` : il n'en reste aucune.
pub(super) fn en_une_ligne(lot: &Lot, actions: &[ActionPassee]) -> Option<ActionPassee> {
    let premiere = actions.first()?;
    let reste = |annulee: bool| actions.iter().any(|a| a.annulable && a.annulee == annulee);
    let annulee = !reste(false) && actions.iter().any(|a| a.annulee);
    let quoi = if actions.len() == 1 { lot.nom.clone() } else { dit!("{} ({} actions)", lot.nom, actions.len()) };
    let video = premiere.video.clone().filter(|video| actions.iter().all(|a| a.video.as_ref() == Some(video)));
    Some(ActionPassee { id: lot.id.clone(), quoi, video, annulable: reste(annulee), annulee, ..premiere.clone() })
}

/// Celles d'une vidéo, ou toutes, un lot sur une ligne ; la plus récente d'abord.
pub(crate) fn liste(atelier: &Atelier, sources: &Sources, video: Option<&Id>) -> Result<Vec<ActionPassee>, Erreur> {
    let mut relu = Relu::rien();
    let lieux = gardees(&atelier.racine, lieux(&atelier.racine, video)?, usize::MAX).into_iter();
    let mut lignes: Vec<(Option<Lot>, Vec<ActionPassee>)> = Vec::new();
    for (_, entree) in entrees(&atelier.racine, lieux, HISTORIQUE_OCTETS) {
        let ligne = passee(&entree, annulable(atelier, sources, &entree, &mut relu));
        let lot = entree.lot.filter(|_| video.is_none());
        match lignes.iter_mut().find(|(le_sien, _)| lot.is_some() && *le_sien == lot) {
            Some((_, actions)) => actions.push(ligne),
            None => lignes.push((lot, vec![ligne])),
        }
    }
    let en_ligne = |(lot, mut actions): (Option<Lot>, Vec<ActionPassee>)| match lot {
        Some(lot) => en_une_ligne(&lot, &actions),
        None => actions.pop(),
    };
    Ok(lignes.into_iter().filter_map(en_ligne).collect())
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
        let lues = |max: u64| lisibles(atelier, lieux(atelier, None).unwrap().iter(), max);
        assert_eq!([lues(999), lues(10_500), lues(13_100)], [0, 2, 5]);
    }
}
