//! Où servent les éléments : un seul relevé des vidéos, pour la liste, la fiche et le retrait.
use regie_formats::{Fiche, Id, VideoLiee};
use std::collections::{BTreeMap, BTreeSet};

/// Les vidéos de chaque élément qui sert.
pub(super) type Usages = BTreeMap<Id, Vec<VideoLiee>>;

pub(super) fn relever<'f>(fiches: impl IntoIterator<Item = &'f Fiche>) -> Usages {
    let mut usages = Usages::new();
    for fiche in fiches {
        let fabriques = fiche.fabriques.values().filter_map(|f| f.element.as_ref());
        let elements: BTreeSet<&Id> = fiche.musique.elements().into_iter().chain(fabriques).collect();
        for element in elements {
            usages.entry(element.clone()).or_default().push(VideoLiee { id: fiche.id.clone(), titre: fiche.titre.clone() });
        }
    }
    usages
}
