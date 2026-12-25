//! Un `.zip` sans compression, écrit au fil de l'eau : une facture en PDF ou une capture n'y gagneraient rien.
use std::io::{self, ErrorKind, Write};

/// « Il faut savoir lire la version 2.0 » ; les noms sont en UTF-8.
const VERSION: u16 = 20;
const NOMS_UTF8: u16 = 1 << 11;

pub(super) struct Zip<S> {
    sortie: S,
    ecrits: u64,
    /// Le sommaire, écrit à la fin.
    sommaire: Vec<u8>,
    nombre: u16,
}

fn court(octets: u64) -> io::Result<u32> {
    // Vingt preuves de 50 Mo : loin des 4 Go où ce format demande une autre écriture.
    u32::try_from(octets).map_err(|_| ErrorKind::FileTooLarge.into())
}

impl<S: Write> Zip<S> {
    pub(super) fn new(sortie: S) -> Self {
        Self { sortie, ecrits: 0, sommaire: Vec::new(), nombre: 0 }
    }

    /// `le` : AAAA-MM-JJTHH:MM:SSZ.
    pub(super) fn ajouter(&mut self, nom: &str, le: &str, contenu: &[u8]) -> io::Result<()> {
        let mut commun = Vec::with_capacity(26);
        for champ in [VERSION, NOMS_UTF8, 0] {
            commun.extend(champ.to_le_bytes());
        }
        commun.extend(date(le));
        let taille = court(contenu.len() as u64)?;
        for champ in [crc32fast::hash(contenu), taille, taille] {
            commun.extend(champ.to_le_bytes());
        }
        commun.extend(u16::try_from(nom.len()).map_err(|_| io::Error::from(ErrorKind::InvalidInput))?.to_le_bytes());
        commun.extend([0, 0]);

        self.sommaire.extend(b"PK\x01\x02");
        self.sommaire.extend(VERSION.to_le_bytes());
        self.sommaire.extend(&commun);
        // Ni commentaire, ni second disque, ni attributs.
        self.sommaire.extend([0; 10]);
        self.sommaire.extend(court(self.ecrits)?.to_le_bytes());
        self.sommaire.extend(nom.as_bytes());
        self.nombre += 1;

        for morceau in [b"PK\x03\x04", &commun[..], nom.as_bytes(), contenu] {
            self.sortie.write_all(morceau)?;
            self.ecrits += morceau.len() as u64;
        }
        Ok(())
    }

    pub(super) fn finir(mut self) -> io::Result<S> {
        self.sortie.write_all(&self.sommaire)?;
        self.sortie.write_all(b"PK\x05\x06\0\0\0\0")?;
        self.sortie.write_all(&self.nombre.to_le_bytes())?;
        self.sortie.write_all(&self.nombre.to_le_bytes())?;
        self.sortie.write_all(&court(self.sommaire.len() as u64)?.to_le_bytes())?;
        self.sortie.write_all(&court(self.ecrits)?.to_le_bytes())?;
        self.sortie.write_all(&[0, 0])?;
        Ok(self.sortie)
    }
}

/// L'heure puis le jour, serrés comme sous MS-DOS. Illisible : le 1er janvier 1980, le premier jour que ce format connaisse.
fn date(le: &str) -> [u8; 4] {
    let nombre = |de: usize, a: usize| le.get(de..a).and_then(|t| t.parse::<u16>().ok());
    let lue = || Some((nombre(0, 4)?.checked_sub(1980).filter(|a| *a < 128)?, nombre(5, 7)?, nombre(8, 10)?, nombre(11, 13)?, nombre(14, 16)?, nombre(17, 19)?));
    let (annee, mois, jour, heure, minute, seconde) = lue().filter(|l| (1..=12).contains(&l.1) && (1..=31).contains(&l.2) && l.3 < 24 && l.4 < 60 && l.5 < 60).unwrap_or((0, 1, 1, 0, 0, 0));
    let ([a, b], [c, d]) = (((heure << 11) | (minute << 5) | (seconde / 2)).to_le_bytes(), ((annee << 9) | (mois << 5) | jour).to_le_bytes());
    [a, b, c, d]
}
