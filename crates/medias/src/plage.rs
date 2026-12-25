//! L'en-tête `Range` : `bytes=a-b`, `a-` ou `-n`, une seule plage.

/// Les bornes comprises, ou `None` si la plage est mal écrite ou hors du fichier.
pub(crate) fn lire(texte: &str, taille: u64) -> Option<(u64, u64)> {
    let (debut, fin) = texte.strip_prefix("bytes=")?.split_once('-')?;
    let dernier = taille.checked_sub(1)?;
    // `parse` accepte « +5 » : on exige des chiffres.
    let nombre = |t: &str| t.bytes().all(|o| o.is_ascii_digit()).then(|| t.parse::<u64>().ok()).flatten();
    let (debut, fin) = match (debut.is_empty(), fin.is_empty()) {
        (false, false) => (nombre(debut)?, nombre(fin)?.min(dernier)),
        (false, true) => (nombre(debut)?, dernier),
        (true, false) => match nombre(fin)? {
            0 => return None,
            n => (taille.saturating_sub(n), dernier),
        },
        (true, true) => return None,
    };
    (debut <= fin).then_some((debut, fin))
}
