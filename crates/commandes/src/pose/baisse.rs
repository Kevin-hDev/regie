//! Où en est la baisse d'une musique sous la voix. La même règle que l'écran : les deux lisent `montages/vecteurs-baisse.json`.
const DESCENTE_S: f64 = 0.3;
/// Après le dernier mot, avant de remonter. Plus long que la descente : elle est toujours en bas quand elle remonte.
const ATTENTE_S: f64 = 0.5;
const REMONTEE_S: f64 = 0.8;

/// `parle` : les passages où l'on parle, dans l'ordre. De 0, la musique à son volume, à 1, baissée en entier.
pub(super) fn part_de_baisse(parle: &[(f64, f64)], t: f64) -> f64 {
    let Some(rang) = parle.partition_point(|(de, _)| *de <= t).checked_sub(1) else { return 0.0 };
    let (de, a) = parle[rang];
    let remonte = a + ATTENTE_S;
    if t > remonte {
        return (1.0 - (t - remonte) / REMONTEE_S).max(0.0);
    }
    let descendu = (t - de) / DESCENTE_S;
    // Elle repart de là où le passage d'avant l'avait laissée.
    if descendu >= 1.0 { 1.0 } else { (part_de_baisse(&parle[..rang], de) + descendu).min(1.0) }
}

#[cfg(test)]
mod essais {
    use super::part_de_baisse;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Vecteurs {
        cas: Vec<Cas>,
    }

    #[derive(Deserialize)]
    struct Cas {
        nom: String,
        voix: Vec<(f64, f64)>,
        parts: Vec<(f64, f64)>,
    }

    #[test]
    fn la_baisse_suit_les_vecteurs_partages_avec_l_ecran() {
        let vecteurs: Vecteurs = serde_json::from_str(include_str!("../montages/vecteurs-baisse.json")).unwrap();
        assert_eq!(vecteurs.cas.len(), 5);
        for Cas { nom, voix, parts } in &vecteurs.cas {
            for (t, attendue) in parts {
                let part = part_de_baisse(voix, *t);
                assert!((part - attendue).abs() < 1e-6, "{nom}, à {t} s : {part} au lieu de {attendue}");
            }
        }
    }
}
