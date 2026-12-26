//! Le branchement : ce qu'une IA lance (`--ia <porte.json>`). Il traduit sa norme, MCP, en demandes à Régie, et ne garde rien.
mod protocole;
mod relais;
mod reveil;

pub use reveil::SANS_FENETRE;

use regie_formats::bornes::IA_LIGNE_OCTETS;
use std::io::{self, BufRead, Read, Write};
use std::path::Path;

/// Jusqu'à la fin de `entree`. Rien d'autre que des réponses ne va dans `sortie`, une par ligne.
/// `programme` : Régie, à réveiller quand elle est fermée.
pub fn servir(mut entree: impl BufRead, mut sortie: impl Write, porte: &Path, programme: Option<&Path>) -> io::Result<()> {
    loop {
        let mut ligne = Vec::new();
        if entree.by_ref().take(IA_LIGNE_OCTETS as u64 + 1).read_until(b'\n', &mut ligne)? == 0 {
            return Ok(());
        }
        let reponse = if ligne.len() > IA_LIGNE_OCTETS && !ligne.ends_with(b"\n") {
            entree.skip_until(b'\n')?;
            Some(protocole::trop_longue())
        } else {
            protocole::repondre(&ligne, |demande| relais::demander(porte, programme, demande))
        };
        if let Some(reponse) = reponse {
            writeln!(sortie, "{reponse}")?;
            sortie.flush()?;
        }
    }
}
