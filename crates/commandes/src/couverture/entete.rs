//! Ce qu'une image dit d'elle dans ses premiers octets : son format et sa taille. Rien n'est décodé, et le nom du fichier ne compte pas.
use std::io::{self, Read, Seek, SeekFrom};

/// Un vrai JPEG en a quelques dizaines avant son image.
const SEGMENTS_MAX: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Format {
    Jpeg,
    Png,
    Webp,
}

impl Format {
    /// Le lecteur de FFmpeg, imposé : le choisir d'après le contenu ouvrirait la porte à tous les autres.
    pub(super) fn lecteur(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg_pipe",
            Self::Png => "png_pipe",
            Self::Webp => "webp_pipe",
        }
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct Entete {
    pub format: Format,
    /// Avant d'être redressée.
    pub largeur: u32,
    pub hauteur: u32,
}

/// `None` : ce n'est pas une de ces images.
pub(super) fn lire(fichier: &mut (impl Read + Seek)) -> io::Result<Option<Entete>> {
    let mut debut = Vec::new();
    fichier.by_ref().take(30).read_to_end(&mut debut)?;
    let (format, taille) = if debut.starts_with(&[0xff, 0xd8]) {
        fichier.seek(SeekFrom::Start(2))?;
        (Format::Jpeg, jpeg(fichier)?)
    } else if debut.starts_with(b"\x89PNG\r\n\x1a\n") {
        (Format::Png, png(&debut))
    } else {
        (Format::Webp, webp(&debut))
    };
    Ok(taille.filter(|(l, h)| *l > 0 && *h > 0).map(|(largeur, hauteur)| Entete { format, largeur, hauteur }))
}

fn jpeg(fichier: &mut (impl Read + Seek)) -> io::Result<Option<(u32, u32)>> {
    let octet = |fichier: &mut dyn Read| {
        let mut octet = [0];
        fichier.read_exact(&mut octet).map(|()| octet[0])
    };
    for _ in 0..SEGMENTS_MAX {
        if octet(fichier)? != 0xff {
            return Ok(None);
        }
        let mut marque = octet(fichier)?;
        // Le remplissage permis entre deux segments.
        for _ in 0..SEGMENTS_MAX {
            if marque != 0xff {
                break;
            }
            marque = octet(fichier)?;
        }
        let mut longueur = [0; 2];
        match marque {
            0x01 | 0xd0..=0xd7 => continue,
            0x00 | 0xd8..=0xda | 0xff => return Ok(None),
            _ => fichier.read_exact(&mut longueur)?,
        }
        if matches!(marque, 0xc0..=0xcf) && !matches!(marque, 0xc4 | 0xc8 | 0xcc) {
            let mut cadre = [0; 5];
            fichier.read_exact(&mut cadre)?;
            return Ok(Some((u32::from(u16::from_be_bytes([cadre[3], cadre[4]])), u32::from(u16::from_be_bytes([cadre[1], cadre[2]])))));
        }
        let Some(suite) = u16::from_be_bytes(longueur).checked_sub(2) else { return Ok(None) };
        fichier.seek(SeekFrom::Current(i64::from(suite)))?;
    }
    Ok(None)
}

fn png(debut: &[u8]) -> Option<(u32, u32)> {
    let nombre = |place: usize| debut.get(place..place + 4)?.try_into().ok().map(u32::from_be_bytes);
    (debut.get(12..16)? == b"IHDR").then_some((nombre(16)?, nombre(20)?))
}

fn webp(debut: &[u8]) -> Option<(u32, u32)> {
    if debut.get(..4)? != b"RIFF" || debut.get(8..12)? != b"WEBP" {
        return None;
    }
    let nombre = |place: usize, octets: usize| Some(debut.get(place..place + octets)?.iter().rev().fold(0, |n, o| n << 8 | u32::from(*o)));
    match debut.get(12..16)? {
        b"VP8X" => Some((nombre(24, 3)? + 1, nombre(27, 3)? + 1)),
        b"VP8L" if debut.get(20) == Some(&0x2f) => nombre(21, 4).map(|n| ((n & 0x3fff) + 1, (n >> 14 & 0x3fff) + 1)),
        b"VP8 " if debut.get(23..26)? == [0x9d, 0x01, 0x2a] => Some((nombre(26, 2)? & 0x3fff, nombre(28, 2)? & 0x3fff)),
        _ => None,
    }
}
