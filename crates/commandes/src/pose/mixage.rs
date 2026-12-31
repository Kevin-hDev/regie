//! Ce qu'on entend d'une partie à un instant de la vidéo : volume, fondus, bords et croisement avec les autres parties de sa
//! piste. La même règle que `ecrans/son/mixage.ts` : les deux lisent les mêmes vecteurs, posés à côté de ce fichier.
use regie_formats::Volume;
use std::f64::consts::FRAC_PI_2;

/// Une partie monte en 10 ms après son début et descend en 10 ms après sa fin : deux parties recollées du même son se
/// recouvrent, et leur somme redonne le son d'origine. Un vrai chevauchement est plus long que ce bord.
pub(super) const BORD_S: f64 = 0.01;

/// Une partie dont la fin est connue. Tout en secondes de la vidéo.
#[derive(Clone, Copy)]
pub(super) struct Bornee<'p> {
    pub debut_s: f64,
    pub fin_s: f64,
    pub volume: &'p Volume,
    pub fondu_debut_s: f64,
    pub fondu_fin_s: f64,
}

/// L'instant de la vidéo où la partie s'arrête : sa durée, la fin du morceau (`reste_s`, étiré), ou celle de la vidéo.
pub(crate) fn fin_de(debut_s: f64, duree_s: Option<f64>, reste_s: f64, video_s: f64) -> f64 {
    debut_s.max(video_s.min(debut_s + duree_s.unwrap_or(f64::INFINITY).min(reste_s.max(0.0))))
}

/// En dB. Droit entre deux points, constant avant le premier et après le dernier.
pub(crate) fn volume_a(volume: &Volume, t: f64) -> f64 {
    let points = match volume {
        Volume::Constant(db) => return *db,
        Volume::Points(points) => points,
    };
    match points.iter().position(|p| p.t >= t) {
        None => points.last().map_or(0.0, |p| p.db),
        Some(0) => points[0].db,
        Some(suivant) => {
            let (avant, apres) = (points[suivant - 1], points[suivant]);
            avant.db + (apres.db - avant.db) * (t - avant.t) / (apres.t - avant.t)
        }
    }
}

fn croisement(parties: &[Bornee], rang: usize, t: f64) -> f64 {
    let ici = &parties[rang];
    let mut gain = 1.0;
    for (autre, partie) in parties.iter().enumerate() {
        let (a, b) = (partie.debut_s.max(ici.debut_s), partie.fin_s.min(ici.fin_s));
        // L'une contient l'autre : croisées, la plus longue descendrait sans jamais remonter. Elles s'ajoutent.
        let contenue = b - a >= (partie.fin_s - partie.debut_s).min(ici.fin_s - ici.debut_s);
        if autre == rang || b - a <= BORD_S || contenue {
            continue;
        }
        let angle = ((t - a) / (b - a)).clamp(0.0, 1.0) * FRAC_PI_2;
        let monte = partie.debut_s < ici.debut_s || (partie.debut_s == ici.debut_s && autre < rang);
        gain *= if monte { angle.sin() } else { angle.cos() };
    }
    gain
}

/// Le gain, à l'instant `t` de la vidéo, de la partie `rang` d'une piste.
pub(super) fn gain_a(parties: &[Bornee], rang: usize, t: f64) -> f64 {
    let Bornee { debut_s, fin_s, volume, fondu_debut_s, fondu_fin_s } = parties[rang];
    let (depuis, duree) = (t - debut_s, fin_s - debut_s);
    if duree <= 0.0 || depuis <= 0.0 || t >= fin_s + BORD_S {
        return 0.0;
    }
    let bords = (depuis / BORD_S).clamp(0.0, 1.0) * ((fin_s + BORD_S - t) / BORD_S).clamp(0.0, 1.0);
    let montee = if fondu_debut_s > 0.0 { (depuis / fondu_debut_s.min(duree)).clamp(0.0, 1.0) } else { 1.0 };
    let descente = if fondu_fin_s > 0.0 { ((fin_s - t) / fondu_fin_s.min(duree)).clamp(0.0, 1.0) } else { 1.0 };
    10_f64.powf(volume_a(volume, depuis) / 20.0) * bords * montee * descente * croisement(parties, rang, t)
}

#[cfg(test)]
mod essais {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Vecteurs<C> {
        cas: Vec<C>,
    }

    #[derive(Deserialize)]
    struct CasMixage {
        nom: String,
        parties: Vec<PartieEcrite>,
        instants: Vec<f64>,
        attendus: Vec<Vec<f64>>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct PartieEcrite {
        debut_s: f64,
        fin_s: f64,
        volume: Volume,
        fondu_debut_s: f64,
        fondu_fin_s: f64,
    }

    #[derive(Deserialize)]
    struct CasVolume {
        volume: Volume,
        instants: Vec<f64>,
        attendus: Vec<f64>,
    }

    #[test]
    fn le_melange_suit_les_vecteurs_partages_avec_l_ecran() {
        let vecteurs: Vecteurs<CasMixage> = serde_json::from_str(include_str!("vecteurs-mixage.json")).unwrap();
        assert_eq!(vecteurs.cas.len(), 6);
        for cas in &vecteurs.cas {
            let parties: Vec<_> = cas.parties.iter().map(|p| Bornee { debut_s: p.debut_s, fin_s: p.fin_s, volume: &p.volume, fondu_debut_s: p.fondu_debut_s, fondu_fin_s: p.fondu_fin_s }).collect();
            assert_eq!(cas.attendus.len(), parties.len(), "{}", cas.nom);
            for (rang, attendus) in cas.attendus.iter().enumerate() {
                assert_eq!(attendus.len(), cas.instants.len(), "{}", cas.nom);
                for (t, attendu) in cas.instants.iter().zip(attendus) {
                    let gain = gain_a(&parties, rang, *t);
                    assert!((gain - attendu).abs() < 1e-6, "{}, partie {rang}, à {t} s : {gain} au lieu de {attendu}", cas.nom);
                }
            }
        }
    }

    #[test]
    fn le_volume_suit_les_vecteurs_partages_avec_l_ecran() {
        let vecteurs: Vecteurs<CasVolume> = serde_json::from_str(include_str!("vecteurs-volume.json")).unwrap();
        assert_eq!(vecteurs.cas.len(), 3);
        for cas in &vecteurs.cas {
            assert_eq!(cas.attendus.len(), cas.instants.len());
            for (t, attendu) in cas.instants.iter().zip(&cas.attendus) {
                assert!((volume_a(&cas.volume, *t) - attendu).abs() < 1e-9, "à {t} s");
            }
        }
    }

    #[test]
    fn une_partie_s_arrete_au_premier_de_ses_trois_bouts() {
        assert_eq!(fin_de(2.0, None, 5.0, 60.0), 7.0);
        assert_eq!(fin_de(2.0, Some(100.0), 200.0, 30.0), 30.0);
        assert_eq!(fin_de(2.0, Some(1.5), 200.0, 30.0), 3.5);
        assert_eq!(fin_de(40.0, None, 5.0, 30.0), 40.0);
        assert_eq!(fin_de(2.0, None, -1.0, 30.0), 2.0);
    }
}
