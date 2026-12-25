//! Une demande portée à Régie ouverte. `porte.json` est relu à chaque fois : Régie peut se fermer et se rouvrir sans que l'IA relance rien.
use regie_formats::bornes::IA_LIGNE_OCTETS;
use regie_formats::{AdressePorte, LettreIa, RetourIa, VERSION_PORTE_IA};
use serde_json::Value;
use std::fs::File;
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::Path;
use std::time::Duration;

const FERMEE: &str = "Régie est fermée. Ouvre-la, puis redemande. Si elle est ouverte, sa porte des IA est fermée : elle s'ouvre dans ses réglages.";
const AUTRE_VERSION: &str = "Régie a changé de version depuis que cette IA l'a lancée. Relance l'IA, puis redemande.";
const TROP_LONGUE: &str = "Cette demande est trop longue : un million de signes au plus.";
/// La demande est peut-être passée : une écriture refaite les yeux fermés serait faite deux fois.
const SANS_REPONSE: &str = "Régie n'a pas répondu. Relis ce que tu voulais changer avant de recommencer : c'est peut-être déjà fait.";
const ILLISIBLE: &str = "Régie a répondu quelque chose que cette IA ne sait pas lire. Relance l'IA, puis redemande.";

const ADRESSE_OCTETS: u64 = 4_096;
const CONNEXION: Duration = Duration::from_secs(2);
/// Une réponse arrive d'un coup, une fois prête : la plus lente relit tout un grand dossier.
const REPONSE: Duration = Duration::from_secs(60);

pub(crate) fn demander(porte: &Path, demande: Value) -> Result<Value, String> {
    let adresse = adresse(porte).map_err(|_| FERMEE)?;
    if adresse.version != VERSION_PORTE_IA {
        return Err(AUTRE_VERSION.into());
    }
    let mut ligne = serde_json::to_vec(&LettreIa { version: VERSION_PORTE_IA, jeton: adresse.jeton, demande }).map_err(|_| ILLISIBLE)?;
    if ligne.len() > IA_LIGNE_OCTETS {
        return Err(TROP_LONGUE.into());
    }
    ligne.push(b'\n');
    let flux = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, adresse.port).into(), CONNEXION).map_err(|_| FERMEE)?;
    let recu = echanger(flux, &ligne).map_err(|_| SANS_REPONSE)?;
    match serde_json::from_slice(&recu).map_err(|_| ILLISIBLE)? {
        RetourIa::Donnees(donnees) => Ok(donnees),
        RetourIa::Refus(refus) => Err(refus),
    }
}

/// Absente, abîmée ou à moitié écrite, elle dit la même chose : personne derrière.
fn adresse(porte: &Path) -> io::Result<AdressePorte> {
    let mut octets = Vec::new();
    File::open(porte)?.take(ADRESSE_OCTETS).read_to_end(&mut octets)?;
    Ok(serde_json::from_slice(&octets)?)
}

fn echanger(mut flux: TcpStream, ligne: &[u8]) -> io::Result<Vec<u8>> {
    flux.set_write_timeout(Some(REPONSE))?;
    flux.set_read_timeout(Some(REPONSE))?;
    flux.write_all(ligne)?;
    let mut recu = Vec::new();
    BufReader::new(flux).take(IA_LIGNE_OCTETS as u64 + 1).read_until(b'\n', &mut recu)?;
    // Sans la fin de la ligne, la réponse est coupée, ou trop longue.
    if recu.ends_with(b"\n") { Ok(recu) } else { Err(ErrorKind::UnexpectedEof.into()) }
}
