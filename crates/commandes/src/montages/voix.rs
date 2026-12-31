//! Les moments où quelqu'un parle : ce sous quoi une musique baisse.
use crate::medias::wav::{MUET, PAS, FREQUENCE};
use crate::pose::mixage::{fin_de, volume_a};
use regie_formats::{Montage, Partie, Rayon};

/// Au-dessus, on parle ; volume du son compris.
const SEUIL_DB: f64 = -30.0;
/// Un silence plus court entre deux passages n'en fait qu'un.
const SILENCE_MIN_S: f64 = 0.5;
/// La durée d'un niveau, en secondes.
const PAS_S: f64 = PAS as f64 / FREQUENCE as f64;

/// Un son, les niveaux de son WAV (à sa vitesse), et la durée de son média.
pub(crate) struct Parle<'m> {
    pub partie: &'m Partie,
    pub niveaux: &'m [u8],
    pub duree_s: f64,
}

/// Les sons où chercher la voix : ceux des pistes Voix qu'on entend, et ceux des plans marqués « Compte comme une voix ».
pub(crate) fn parlantes(montage: &Montage) -> Vec<Partie> {
    // Un plan qui ne compte pas est rendu muet avant de joindre : deux moitiés d'une coupe se joindraient sinon.
    let mut sans = montage.clone();
    sans.plans.iter_mut().filter(|p| !p.compte_comme_voix).for_each(|p| p.muet = true);
    let pistes = montage.pistes.iter().filter(|p| p.sorte == Rayon::Voix && !p.coupee).flat_map(|p| p.parties.iter().cloned());
    pistes.chain(super::sons::sons_des_plans(&sans)).collect()
}

pub(crate) fn passages(morceaux: &[Parle<'_>], duree_s: f64) -> Vec<(f64, f64)> {
    let mut parle = vec![false; (duree_s / PAS_S).ceil() as usize];
    for Parle { partie, niveaux, duree_s: media_s } in morceaux {
        let reste_s = (media_s - partie.depart_s) / partie.vitesse;
        let fin_s = fin_de(partie.debut_s, partie.duree_s, reste_s, duree_s);
        let depart = partie.depart_s / partie.vitesse;
        let (de, a) = ((partie.debut_s / PAS_S).round() as usize, (fin_s / PAS_S).round() as usize);
        for (rang, dit) in parle.iter_mut().enumerate().take(a).skip(de) {
            let depuis = rang as f64 * PAS_S - partie.debut_s;
            let niveau = niveaux.get(((depart + depuis) / PAS_S).round() as usize).copied().unwrap_or(MUET);
            *dit |= niveau != MUET && volume_a(&partie.volume, depuis) - f64::from(niveau) / 2.0 > SEUIL_DB;
        }
    }
    let mut passages: Vec<(usize, usize)> = Vec::new();
    for (rang, _) in parle.iter().enumerate().filter(|(_, dit)| **dit) {
        match passages.last_mut() {
            Some((_, fin)) if ((rang - *fin) as f64) * PAS_S < SILENCE_MIN_S - 1e-9 => *fin = rang + 1,
            _ => passages.push((rang, rang + 1)),
        }
    }
    passages.into_iter().map(|(de, a)| (de as f64 / 100.0, a as f64 / 100.0)).collect()
}
