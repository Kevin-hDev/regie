//! Un titre lisible à partir d'un nom de dossier ou de fichier.
use super::mots::compose;
use regie_formats::bornes::NOM_CARACTERES;

fn nombre(mot: &str, chiffres: usize, bornes: std::ops::RangeInclusive<u32>) -> bool {
    mot.len() == chiffres && mot.bytes().all(|o| o.is_ascii_digit()) && mot.parse().is_ok_and(|n| bornes.contains(&n))
}

/// Combien de mots la date de tête occupe : « 2026 12 24 », « 24 12 2026 » ou « 20261224 ».
fn date_de_tete(mots: &[&str]) -> usize {
    let (annee, mois, jour) = (|m| nombre(m, 4, 1900..=2199), |m| nombre(m, 2, 1..=12), |m| nombre(m, 2, 1..=31));
    match mots {
        [a, m, j, ..] if annee(a) && mois(m) && jour(j) => 3,
        [j, m, a, ..] if annee(a) && mois(m) && jour(j) => 3,
        [d, ..] if d.len() == 8 && d.is_ascii() && annee(&d[..4]) && mois(&d[4..6]) && jour(&d[6..]) => 1,
        _ => 0,
    }
}

pub(crate) fn titre(nom: &str) -> String {
    let nom = compose(nom);
    let mots: Vec<&str> = nom.split(|c: char| c == '-' || c == '_' || c.is_whitespace()).filter(|m| !m.is_empty()).collect();
    let reste = &mots[date_de_tete(&mots)..];
    let lisible = if reste.is_empty() { mots.join(" ") } else { reste.join(" ") };
    let lisible = if lisible.is_empty() { nom.into_owned() } else { lisible };
    lisible.chars().take(NOM_CARACTERES).collect()
}

#[cfg(test)]
mod essais {
    #[test]
    fn le_titre_se_lit() {
        for (nom, attendu) in [
            ("2026-12-24-le_lac", "le lac"), ("20261224 noël", "noël"), ("24-12-2026_fête", "fête"), ("2026-12-24", "2026 12 24"), ("2026-13-45-x", "2026 13 45 x"),
            ("vlog-3", "vlog 3"), ("---", "---"), ("e\u{301}te\u{301}", "été"), ("20261224é", "20261224é"),
        ] {
            assert_eq!(super::titre(nom), attendu);
        }
        assert_eq!(super::titre(&"é".repeat(300)).chars().count(), 200);
    }
}
