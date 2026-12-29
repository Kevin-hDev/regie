//! Le volume d'un plan qu'on coupe : chaque moitié garde celui qu'on y entendait. La même règle que
//! `ecrans/ecrans/video/pistes/volume.ts` : les deux lisent les mêmes vecteurs, posés à côté de ce fichier.
use crate::pose::mixage::volume_a;
use regie_formats::bornes::POINTS_VOLUME_MIN;
use regie_formats::{PointVolume, Volume};

/// Comme `Math.round` de la page, au pas près.
fn au_pas(valeur: f64, pas: f64) -> f64 {
    let rond = |v: f64| (v + 0.5).floor();
    rond(rond(valeur / pas) * pas * 1e6) / 1e6
}

/// Les points se comptent depuis `de`. Un volume en demande deux : il n'en reste qu'un là où plus rien ne bougeait.
pub(crate) fn recouper(volume: &Volume, de: f64, a: f64) -> Volume {
    let Volume::Points(points) = volume else { return volume.clone() };
    let bord = |t: f64| PointVolume { t, db: au_pas(volume_a(volume, t), 0.01) };
    let avant = points.first().filter(|p| p.t < de).map(|_| bord(de));
    let apres = points.last().filter(|p| p.t > a).map(|_| bord(a));
    let dedans = points.iter().copied().filter(|p| (de..=a).contains(&p.t));
    let mut gardes: Vec<_> = avant.into_iter().chain(dedans).chain(apres).map(|p| PointVolume { t: au_pas(p.t - de, 0.001), db: p.db }).collect();
    gardes.dedup_by(|suivant, garde| suivant.t <= garde.t);
    match gardes.first() {
        Some(seul) if gardes.len() < POINTS_VOLUME_MIN => Volume::Constant(seul.db),
        _ => Volume::Points(gardes),
    }
}
