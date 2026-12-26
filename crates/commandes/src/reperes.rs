//! De quoi retrouver un fichier sans le lire en entier : sa taille et l'empreinte de ses deux bouts.
use regie_formats::Repere;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const BOUT: u64 = 64 * 1024;

pub(crate) fn octets_de(contenu: &[u8]) -> [u8; 32] {
    Sha256::digest(contenu).into()
}

pub(crate) fn empreinte(octets: &[u8]) -> String {
    octets_de(octets).iter().map(|o| format!("{o:02x}")).collect()
}

pub(crate) fn repere(chemin: &Path) -> std::io::Result<Repere> {
    let mut fichier = File::open(chemin)?;
    let octets = fichier.metadata()?.len();
    let mut bouts = Vec::new();
    (&mut fichier).take(BOUT).read_to_end(&mut bouts)?;
    if octets > BOUT {
        fichier.seek(SeekFrom::Start(octets - BOUT.min(octets - BOUT)))?;
        fichier.take(BOUT).read_to_end(&mut bouts)?;
    }
    Ok(Repere { octets, bouts: empreinte(&bouts) })
}

/// Un fichier qu'on n'a pas pu lire : il garde sa taille, et ne ressemblera jamais à un autre.
pub(crate) fn inconnu(octets: u64) -> Repere {
    Repere { octets, bouts: String::new() }
}
