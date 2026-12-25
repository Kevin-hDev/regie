//! Le mélange en cours, écrit sur le disque et pas en mémoire : une heure de son pèse 1,4 Go.
use super::{Trame, F};
use crate::ecriture::nom_a_cote;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub(super) const OCTETS_PAR_TRAME: u64 = 8;
const BLOC: u64 = 8192;

pub(super) struct Brouillon {
    fichier: File,
    /// Seulement si le système n'a pas voulu retirer un fichier encore ouvert.
    nom: Option<PathBuf>,
    /// En échantillons.
    pub total: u64,
    octets: Vec<u8>,
    trames: Vec<Trame>,
}

impl Brouillon {
    /// Du silence, sur `total` échantillons.
    pub(super) fn creer(dossier: &Path, total: u64) -> io::Result<Self> {
        fs::create_dir_all(dossier)?;
        let nom = nom_a_cote(dossier);
        let fichier = File::options().read(true).write(true).create_new(true).open(&nom)?;
        // Son nom part tout de suite, le contenu avec le dernier qui le tient : même tuée en route, l'appli ne laisse rien.
        let nom = fs::remove_file(&nom).err().map(|_| nom);
        let brouillon = Self { fichier, nom, total, octets: Vec::new(), trames: Vec::new() };
        brouillon.fichier.set_len(total * OCTETS_PAR_TRAME)?;
        Ok(brouillon)
    }

    fn lire(&mut self, debut: u64, nombre: u64) -> io::Result<()> {
        self.octets.resize((nombre * OCTETS_PAR_TRAME) as usize, 0);
        self.fichier.seek(SeekFrom::Start(debut * OCTETS_PAR_TRAME))?;
        self.fichier.read_exact(&mut self.octets)?;
        self.trames.clear();
        self.trames.extend(self.octets.as_chunks().0.iter().map(trame));
        Ok(())
    }

    /// `geste` reçoit chaque échantillon de la plage, dans l'ordre, avec sa place dans la plage. Ce qui dépasse la fin est ignoré.
    pub(super) fn modifier(&mut self, debut: u64, nombre: u64, mut geste: impl FnMut(u64, &mut Trame)) -> io::Result<()> {
        let fin = debut.saturating_add(nombre).min(self.total);
        let mut ici = debut;
        while ici < fin {
            let bloc = BLOC.min(fin - ici);
            self.lire(ici, bloc)?;
            self.octets.clear();
            for (rang, trame) in self.trames.iter_mut().enumerate() {
                geste(ici - debut + rang as u64, trame);
                self.octets.extend(trame.iter().flat_map(|voie| voie.to_le_bytes()));
            }
            self.fichier.seek(SeekFrom::Start(ici * OCTETS_PAR_TRAME))?;
            self.fichier.write_all(&self.octets)?;
            ici += bloc;
        }
        Ok(())
    }

    /// Les échantillons à partir de `debut`, un bloc au plus, chacun avec son gain ; rien après la fin.
    pub(super) fn verser(&mut self, debut: u64, dans: &mut Vec<u8>, gain: impl Fn(u64) -> f64) -> io::Result<u64> {
        let nombre = BLOC.min(self.total.saturating_sub(debut));
        self.lire(debut, nombre)?;
        for (rang, trame) in self.trames.iter().enumerate() {
            let gain = gain(debut + rang as u64);
            dans.extend(trame.iter().flat_map(|voie| ((f64::from(*voie) * gain) as f32).to_le_bytes()));
        }
        Ok(nombre)
    }

    pub(super) fn duree_s(&self) -> f64 {
        self.total as f64 / F
    }
}

impl Drop for Brouillon {
    fn drop(&mut self) {
        if let Some(nom) = &self.nom {
            crate::ecriture::retirer_temporaire(nom);
        }
    }
}

/// Un fichier de son peut porter des valeurs qui n'en sont pas ; une seule rendrait muet tout ce qu'on y ajoute.
pub(super) fn trame(octets: &[u8; OCTETS_PAR_TRAME as usize]) -> Trame {
    let [a, b, c, d, e, f, g, h] = *octets;
    [[a, b, c, d], [e, f, g, h]].map(|voie| Some(f32::from_le_bytes(voie)).filter(|lue| lue.is_finite()).unwrap_or(0.0))
}
