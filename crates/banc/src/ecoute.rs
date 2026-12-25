//! `--ecoute <dossier>` : de faux programmes à la place de whisper et de curl, et le modèle minuscule qu'ils livrent.
use regie_commandes::ModeleAttendu;
use std::fs;
use std::path::{Path, PathBuf};

const ILLISIBLE: &str = "--ecoute : le fichier « attendu » manque ou ne se lit pas";

pub struct Ecoute {
    pub whisper: Option<PathBuf>,
    pub curl: Option<PathBuf>,
    pub modele: ModeleAttendu,
}

/// `attendu` : la taille du modèle, puis son empreinte, une par ligne.
pub fn lire(dossier: &Path) -> Result<Ecoute, String> {
    let attendu = fs::read_to_string(dossier.join("attendu")).map_err(|_| ILLISIBLE)?;
    let mut lignes = attendu.lines();
    let (Some(octets), Some(empreinte)) = (lignes.next().and_then(|l| l.parse().ok()), lignes.next()) else { return Err(ILLISIBLE.into()) };
    let present = |nom: &str| Some(dossier.join(nom)).filter(|p| p.is_file());
    let modele = ModeleAttendu { octets, empreinte: empreinte.into(), adresse: "https://exemple.invalid/modele.bin".into(), ..Default::default() };
    Ok(Ecoute { whisper: present("whisper-cli"), curl: present("curl"), modele })
}

#[cfg(test)]
mod essais {
    use super::lire;
    use std::fs;

    #[test]
    fn le_fichier_attendu_dit_la_taille_puis_l_empreinte() {
        let dossier = tempfile::tempdir().unwrap();
        assert!(lire(dossier.path()).is_err(), "sans fichier");
        fs::write(dossier.path().join("curl"), "").unwrap();
        for (contenu, juste) in [("5000\nabc\n", true), ("5000\n", false), ("cinq mille\nabc\n", false)] {
            fs::write(dossier.path().join("attendu"), contenu).unwrap();
            match lire(dossier.path()) {
                Ok(e) => {
                    assert!(juste, "{contenu}");
                    assert_eq!((e.modele.octets, e.modele.empreinte.as_str()), (5000, "abc"));
                    assert!(e.curl.is_some() && e.whisper.is_none());
                }
                Err(cause) => assert!(!juste && cause.contains("attendu"), "{contenu}"),
            }
        }
    }
}
