//! Où servent les éléments : un seul relevé des vidéos, pour la liste, la fiche et le retrait.
use crate::montages::MontageResume;
use regie_formats::{Fiche, Id, OrigineMedia, VideoLiee};
use std::collections::{BTreeMap, BTreeSet};

/// Les vidéos de chaque élément qui sert.
pub(super) type Usages = BTreeMap<Id, Vec<VideoLiee>>;

pub(super) fn relever<'f>(fiches: impl IntoIterator<Item = &'f Fiche>, montages: &BTreeMap<Id, MontageResume>) -> Usages {
    let mut usages = Usages::new();
    for fiche in fiches {
        let fabriques = fiche.fabriques.values().filter_map(|f| f.element.as_ref());
        let medias = match montages.get(&fiche.id) {
            Some(MontageResume::Lu { medias, .. }) => &medias[..],
            _ => &[],
        };
        let montes = medias.iter().filter(|m| m.origine == OrigineMedia::Bibliotheque {}).map(|m| &m.id);
        let elements: BTreeSet<&Id> = fiche.musique.elements().into_iter().chain(fabriques).chain(montes).collect();
        for element in elements {
            usages.entry(element.clone()).or_default().push(VideoLiee { id: fiche.id.clone(), titre: fiche.titre.clone() });
        }
    }
    usages
}
