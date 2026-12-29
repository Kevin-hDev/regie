//! Le son d'un média tel qu'on l'entend et tel qu'il sortira : un WAV à sa vitesse, et ses niveaux tirés du même passage.
use super::Medias;
use crate::pose::{Source, Trame};
use crate::programmes::Echec;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::AtomicBool;

pub(crate) const FREQUENCE: u64 = 48_000;
/// Un niveau toutes les 10 ms.
pub(crate) const PAS: u64 = FREQUENCE / 100;
/// Ce qui amène le son à 48 000 Hz avec son premier échantillon à sa place, même s'il commence après l'image.
pub(crate) const CALE: &str = "aresample=48000:async=1:first_pts=0";
/// La crête d'un silence.
pub(crate) const MUET: u8 = 255;

/// En demi-décibels sous 0.
fn niveau(crete: f32) -> u8 {
    if crete <= 0.0 { MUET } else { (-40.0 * crete.log10()).round().clamp(0.0, 254.0) as u8 }
}

fn entete(trames: u64) -> io::Result<[u8; 44]> {
    let octets = u32::try_from(trames * 4).ok().filter(|n| n.checked_add(36).is_some()).ok_or(io::ErrorKind::FileTooLarge)?;
    let mut t = [0; 44];
    // PCM, deux voies, 48 000 Hz, 16 bits.
    let parties: [&[u8]; 9] = [b"RIFF", &(octets + 36).to_le_bytes(), b"WAVEfmt ", &16_u32.to_le_bytes(), &[1, 0, 2, 0], &48_000_u32.to_le_bytes(), &192_000_u32.to_le_bytes(), &[4, 0, 16, 0], b"data"];
    let debut = parties.concat();
    t[..40].copy_from_slice(&debut);
    t[40..].copy_from_slice(&octets.to_le_bytes());
    Ok(t)
}

impl Medias {
    /// `trames` : la durée du média à cette vitesse, complétée par du silence.
    pub(crate) fn ecrire_le_son(&self, cle: &str, chemin: &Path, filtres: &str, trames: u64, arret: &AtomicBool) -> Result<(), Echec> {
        let mut cretes = vec![0.0_f32; trames.div_ceil(PAS) as usize];
        let source = Source::ouvrir(&self.programmes, chemin, filtres, arret)?;
        std::fs::create_dir_all(&self.copies.dossier)?;
        crate::pose::place::verifier(&[(&self.copies.dossier, trames * 4)]).map_err(|_| Echec::from(io::Error::from(io::ErrorKind::StorageFull)))?;
        self.copies.fabriquer(cle, "wav", |sortie| {
            let mut wav = BufWriter::new(File::create(sortie)?);
            wav.write_all(&entete(trames)?)?;
            let mut poser = |place: u64, lues: &[Trame]| -> Result<(), Echec> {
                for (rang, voies) in (place..trames).zip(lues) {
                    let crete = &mut cretes[(rang / PAS) as usize];
                    for voie in voies {
                        *crete = crete.max(voie.abs());
                        wav.write_all(&((voie.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())?;
                    }
                }
                Ok(())
            };
            let lues = source.lire(trames, arret, &mut poser)?;
            for _ in lues..trames {
                wav.write_all(&[0; 4])?;
            }
            Ok::<_, Echec>(wav.flush()?)
        })?;
        let niveaux: Vec<u8> = cretes.into_iter().map(niveau).collect();
        self.copies.fabriquer(cle, "niveaux", |sortie| std::fs::write(sortie, &niveaux).map_err(Echec::from))?;
        Ok(())
    }
}
