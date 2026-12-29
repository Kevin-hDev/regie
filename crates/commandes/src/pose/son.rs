//! Lire un son au fil de l'eau, à 48 000 échantillons par seconde et en stéréo, sans jamais le garder.
use super::brouillon::{trame, OCTETS_PAR_TRAME};
use super::{patience, Trame, F};
use crate::programmes::{executer, executer_en_flux, Echec};
use crate::Programmes;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// La place du premier échantillon d'un bloc, et le bloc.
type Reception<'r> = &'r mut dyn FnMut(u64, &[Trame]) -> Result<(), Echec>;

/// Un son prêt à être lu autant de fois qu'il faut.
pub(crate) struct Source<'s> {
    programmes: &'s Programmes,
    chemin: &'s Path,
    filtres: String,
}

impl<'s> Source<'s> {
    /// `filtres` : ce qui change le son avant qu'il soit rendu à 48 000 Hz. Jamais un texte venu de l'utilisateur.
    pub(crate) fn ouvrir(programmes: &'s Programmes, chemin: &'s Path, filtres: &str, arret: &AtomicBool) -> Result<Self, Echec> {
        // À l'écoute, un son mono sort aussi fort des deux côtés ; FFmpeg, lui, le baisserait de 3 dB.
        let stereo = if voies(programmes, chemin, arret)? == 1 { "pan=stereo|c0=c0|c1=c0" } else { "aformat=channel_layouts=stereo" };
        Ok(Self { programmes, chemin, filtres: format!("{filtres},{stereo}") })
    }

    /// `max` échantillons au plus. Rend combien il y en a eu.
    pub(crate) fn lire(&self, max: u64, arret: &AtomicBool, recevoir: Reception<'_>) -> Result<u64, Echec> {
        let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
        commande.arg("-i").arg(self.chemin).args(["-map", "0:a:0", "-af", &format!("{},atrim=end_sample={max}", self.filtres)]);
        commande.args(["-ar", "48000", "-ac", "2", "-f", "f32le", "pipe:1"]);
        let (mut place, mut coupee, mut trames) = (0, Vec::new(), Vec::new());
        executer_en_flux(commande, patience(max as f64 / F), arret, None, &mut |morceau| {
            // Un morceau peut s'arrêter au milieu d'un échantillon.
            coupee.extend_from_slice(morceau);
            trames.clear();
            trames.extend(coupee.as_chunks().0.iter().map(trame));
            coupee.drain(..trames.len() * OCTETS_PAR_TRAME as usize);
            recevoir(place, &trames)?;
            place += trames.len() as u64;
            Ok(())
        })?;
        Ok(place)
    }
}

fn voies(programmes: &Programmes, chemin: &Path, arret: &AtomicBool) -> Result<u32, Echec> {
    let mut commande = programmes.ffprobe().map_err(|_| Echec::Absent)?;
    commande.args(["-select_streams", "a:0", "-show_entries", "stream=channels", "-of", "default=nw=1:nk=1"]).arg(chemin);
    let mut dit = Vec::new();
    executer(commande, Duration::from_secs(30), arret, |morceau| dit.extend_from_slice(morceau))?;
    // Un conteneur à programmes (.mts) répète le même flux : la première ligne suffit.
    String::from_utf8_lossy(&dit).lines().next().and_then(|ligne| ligne.trim().parse().ok()).ok_or(Echec::Refuse)
}
