//! Ce qu'il faut écouter d'un montage pour l'écrire : les plans et les voix qu'on entend, dans le temps de leur fichier.
use crate::montages::sous_titres::passages;
use regie_formats::{Id, Montage, Rayon};
use std::collections::BTreeMap;
use std::ops::Range;

/// whisper recharge son modèle à chaque passage, et comprend mal un bout sans ce qui l'entoure : deux passages plus proches n'en font qu'un.
const ECART_S: f64 = 5.0;

/// Par média, sans qu'aucun passage n'en recouvre un autre. Ni la musique ni les bruitages : whisper y inventerait des paroles.
pub(super) fn a_ecouter(montage: &Montage) -> BTreeMap<Id, Vec<Range<f64>>> {
    let mut par_media: BTreeMap<Id, Vec<Range<f64>>> = BTreeMap::new();
    for passage in passages(montage, |piste| piste.sorte == Rayon::Voix) {
        let Some(media) = montage.media(passage.media).filter(|m| m.mesures.codec_son.is_some()) else { continue };
        let plage = passage.depart_s..passage.bout_s().min(media.mesures.duree_s);
        if plage.start < plage.end {
            par_media.entry(media.id.clone()).or_default().push(plage);
        }
    }
    par_media.values_mut().for_each(reunir);
    par_media
}

fn reunir(plages: &mut Vec<Range<f64>>) {
    plages.sort_by(|a, b| a.start.total_cmp(&b.start));
    plages.dedup_by(|suivante, avant| {
        let proche = suivante.start - avant.end <= ECART_S;
        if proche {
            avant.end = avant.end.max(suivante.end);
        }
        proche
    });
}
