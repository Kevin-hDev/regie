//! Une demande portée à Régie. `porte.json` est relu à chaque fois : Régie peut se fermer et se rouvrir sans que l'IA relance rien.
use crate::reveil::reveiller;
use regie_formats::bornes::{IA_LIGNE_OCTETS, IA_SALUT_OCTETS};
use regie_formats::{preuve, AdressePorte, LettreIa, PreuveIa, RetourIa, SalutIa, VERSION_PORTE_IA};
use serde_json::Value;
use std::fs::File;
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::Path;
use std::time::Duration;

const FERMEE: &str = "Régie ne répond pas. Le plus souvent, sa porte des IA est fermée : l'utilisateur l'ouvre dans ses réglages, « Connecter une IA ».";
const AUTRE_VERSION: &str = "Régie a changé de version depuis que cette IA l'a lancée. Relance l'IA, puis redemande.";
const TROP_LONGUE: &str = "Cette demande est trop longue : un million de signes au plus.";
/// Une autre IA l'occupe : elle sert une demande à la fois.
const OCCUPEE: &str = "Régie est occupée par une autre demande. Rien n'est parti : redemande dans un instant.";
/// La demande est peut-être passée : une écriture refaite les yeux fermés serait faite deux fois.
const SANS_REPONSE: &str = "Régie n'a pas répondu. Relis ce que tu voulais changer avant de recommencer : c'est peut-être déjà fait.";
const ILLISIBLE: &str = "Régie a répondu quelque chose que cette IA ne sait pas lire. Relance l'IA, puis redemande.";

const ADRESSE_OCTETS: u64 = 4_096;
const CONNEXION: Duration = Duration::from_secs(2);
/// Une réponse arrive d'un coup, une fois prête : la plus lente relit tout un grand dossier.
const REPONSE: Duration = Duration::from_secs(60);
/// Cent actions, dont chacune peut fabriquer une image.
const REPONSE_D_UN_LOT: Duration = Duration::from_secs(600);

pub(crate) fn demander(porte: &Path, programme: Option<&Path>, demande: Value) -> Result<Value, String> {
    let patience = if demande["type"] == "agir" { REPONSE_D_UN_LOT } else { REPONSE };
    let ouverte = || match joindre(porte, patience) {
        Err(FERMEE) => None,
        vue => Some(vue),
    };
    let (jeton, mut flux) = ouverte().or_else(|| reveiller(programme?, ouverte)).unwrap_or(Err(FERMEE))?;
    let lettre = serde_json::to_vec(&LettreIa { version: VERSION_PORTE_IA, jeton, demande }).map_err(|_| ILLISIBLE)?;
    if lettre.len() > IA_LIGNE_OCTETS {
        return Err(TROP_LONGUE.into());
    }
    let recu = echanger(&mut flux, lettre, IA_LIGNE_OCTETS).map_err(|_| SANS_REPONSE)?;
    match serde_json::from_slice(&recu).map_err(|_| ILLISIBLE)? {
        RetourIa::Donnees(donnees) => Ok(donnees),
        RetourIa::Refus(refus) => Err(refus),
    }
}

/// Le jeton, et Régie au bout du fil : elle seule sait prouver qu'elle l'a.
fn joindre(porte: &Path, patience: Duration) -> Result<(String, TcpStream), &'static str> {
    let adresse = adresse(porte).map_err(|_| FERMEE)?;
    if adresse.version != VERSION_PORTE_IA {
        return Err(AUTRE_VERSION);
    }
    let mut flux = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, adresse.port).into(), CONNEXION).map_err(|_| FERMEE)?;
    let hasard = uuid::Uuid::new_v4().simple().to_string();
    match saluer(&mut flux, &hasard, patience) {
        Ok(rendue) if rendue.preuve == preuve(&adresse.jeton, &hasard) => Ok((adresse.jeton, flux)),
        Err(panne) if matches!(panne.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => Err(OCCUPEE),
        _ => Err(FERMEE),
    }
}

fn saluer(flux: &mut TcpStream, hasard: &str, patience: Duration) -> io::Result<PreuveIa> {
    flux.set_write_timeout(Some(REPONSE))?;
    flux.set_read_timeout(Some(patience))?;
    let salut = serde_json::to_vec(&SalutIa { hasard: hasard.into() })?;
    Ok(serde_json::from_slice(&echanger(flux, salut, IA_SALUT_OCTETS)?)?)
}

/// Absente, abîmée ou à moitié écrite, elle dit la même chose : personne derrière.
fn adresse(porte: &Path) -> io::Result<AdressePorte> {
    let mut octets = Vec::new();
    File::open(porte)?.take(ADRESSE_OCTETS).read_to_end(&mut octets)?;
    Ok(serde_json::from_slice(&octets)?)
}

/// Une ligne contre une ligne. Régie n'envoie rien d'avance : il n'y a rien à garder de l'une à l'autre.
fn echanger(flux: &mut TcpStream, mut ligne: Vec<u8>, octets: usize) -> io::Result<Vec<u8>> {
    ligne.push(b'\n');
    flux.write_all(&ligne)?;
    let mut recu = Vec::new();
    BufReader::new(flux).take(octets as u64 + 1).read_until(b'\n', &mut recu)?;
    // Sans la fin de la ligne, la réponse est coupée, ou trop longue.
    if recu.ends_with(b"\n") { Ok(recu) } else { Err(ErrorKind::UnexpectedEof.into()) }
}
