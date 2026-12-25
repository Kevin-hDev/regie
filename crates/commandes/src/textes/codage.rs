//! UTF-8 et UTF-16 avec marque d'ordre se réécrivent tels quels ; tout autre codage est seulement montré.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Codage {
    Utf8,
    Utf8Marque,
    Utf16Petit,
    Utf16Grand,
    Autre,
}

/// Windows-1252, de 0x80 à 0x9F : les guillemets, l'apostrophe courbe, « œ » et « € ». Le reste est comme en Latin-1.
const WINDOWS: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

fn ancien(octet: u8) -> char {
    usize::from(octet).checked_sub(0x80).and_then(|i| WINDOWS.get(i)).copied().unwrap_or(char::from(octet))
}

pub(crate) struct Decode {
    /// Fins de ligne ramenées à `\n`, comme un champ de saisie les rend.
    pub contenu: String,
    pub codage: Codage,
    pub fin: &'static str,
}

fn utf16(octets: &[u8], lire: fn([u8; 2]) -> u16) -> Option<String> {
    let (paires, reste) = octets.as_chunks::<2>();
    if !reste.is_empty() {
        return None;
    }
    char::decode_utf16(paires.iter().map(|&p| lire(p))).collect::<Result<_, _>>().ok()
}

pub(crate) fn decoder(octets: &[u8]) -> Decode {
    let strict = match octets {
        [0xEF, 0xBB, 0xBF, reste @ ..] => std::str::from_utf8(reste).ok().map(|t| (t.to_owned(), Codage::Utf8Marque)),
        [0xFF, 0xFE, reste @ ..] => utf16(reste, u16::from_le_bytes).map(|t| (t, Codage::Utf16Petit)),
        [0xFE, 0xFF, reste @ ..] => utf16(reste, u16::from_be_bytes).map(|t| (t, Codage::Utf16Grand)),
        // Un octet nul : ce n'est pas du texte écrit en UTF-8.
        _ => std::str::from_utf8(octets).ok().filter(|t| !t.contains('\0')).map(|t| (t.to_owned(), Codage::Utf8)),
    };
    let (texte, codage) = strict.unwrap_or_else(|| (octets.iter().map(|&o| ancien(o)).collect(), Codage::Autre));
    let fin = if texte.contains("\r\n") {
        "\r\n"
    } else if texte.contains('\r') && !texte.contains('\n') {
        "\r"
    } else {
        "\n"
    };
    let contenu = texte.replace("\r\n", "\n").replace('\r', "\n");
    Decode { contenu, codage, fin }
}

/// `None` pour un codage qu'on ne sait pas réécrire.
pub(crate) fn encoder(contenu: &str, codage: Codage, fin: &str) -> Option<Vec<u8>> {
    let texte = contenu.replace("\r\n", "\n").replace('\r', "\n").replace('\n', fin);
    let en16 = |marque: [u8; 2], ecrire: fn(u16) -> [u8; 2]| marque.into_iter().chain(texte.encode_utf16().flat_map(ecrire)).collect();
    match codage {
        Codage::Utf8 => Some(texte.into_bytes()),
        Codage::Utf8Marque => Some([&[0xEF, 0xBB, 0xBF], texte.as_bytes()].concat()),
        Codage::Utf16Petit => Some(en16([0xFF, 0xFE], u16::to_le_bytes)),
        Codage::Utf16Grand => Some(en16([0xFE, 0xFF], u16::to_be_bytes)),
        Codage::Autre => None,
    }
}
