//! Le dessin d'un son : la plus forte valeur de chaque millième de sa durée. Lu au fil de l'eau, gardé dans le cache.
use super::lecture::{ouvrir, verifier, ILLISIBLE};
use super::{mesurer::mesurer, patience, Medias};
use crate::cache::cle;
use crate::chemins::lire_borne;
use crate::erreurs::remettre;
use crate::programmes::{executer_en_flux, Echec};
use crate::Regie;
use regie_formats::bornes::ONDE_BARRES;
use regie_formats::{Erreur, GenreTravail, Id};
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// À changer avec la façon de lire : les ondes déjà faites seront refaites.
const RECETTE: &str = "onde 1";
const EXTENSION: &str = "onde";
const FREQUENCE: f64 = 48_000.0;
/// Le premier son à sa place, même s'il commence après l'image. Les deux côtés : opposés, ils s'annuleraient en un seul.
const LECTURE: [&str; 10] = ["-map", "0:a:0", "-af", "aresample=48000:async=1:first_pts=0", "-ar", "48000", "-ac", "2", "-f", "s16le"];

pub(crate) fn onde(regie: &Regie, video: &Id, relatif: &str) -> Result<Vec<u8>, Erreur> {
    let (chemin, trace) = ouvrir(regie, video, relatif)?;
    let medias = &regie.medias;
    let cle = cle(RECETTE, &chemin, trace.octets, trace.modifie);
    if let Some(gardee) = medias.onde_gardee(&cle) {
        return Ok(gardee);
    }
    medias.programmes.ffmpeg().and(medias.programmes.ffprobe())?;
    // Le contrat n'a pas de genre pour l'onde : c'est une mesure, mais que quelqu'un attend devant l'écran.
    medias.travaux.sans_attendre(GenreTravail::Mesurer, |suivi| {
        let _seule = medias.onde.lock().unwrap_or_else(|e| e.into_inner());
        // Demandée deux fois en même temps, la première vient de la faire.
        if let Some(gardee) = medias.onde_gardee(&cle) {
            return Ok(gardee);
        }
        let barres = medias.dessiner(&chemin, suivi.arret).map_err(|e| e.dire(ILLISIBLE))?;
        verifier(&chemin, trace)?;
        // L'onde est là : un cache qu'on ne peut pas écrire n'empêche pas de la montrer.
        if let Err(panne) = medias.cache.fabriquer(&cle, EXTENSION, |sortie| std::fs::write(sortie, &barres)) {
            remettre(panne.kind());
        }
        Ok(barres)
    })
}

impl Medias {
    fn onde_gardee(&self, cle: &str) -> Option<Vec<u8>> {
        let gardee = self.cache.trouver(cle, EXTENSION)?;
        self.cache.servi(&gardee);
        lire_borne(&gardee, ONDE_BARRES as u64).ok().filter(|b| b.is_empty() || b.len() == ONDE_BARRES)
    }

    fn dessiner(&self, chemin: &Path, arret: &AtomicBool) -> Result<Vec<u8>, Echec> {
        let mesures = mesurer(&self.programmes, chemin, arret)?;
        if mesures.codec_son.is_none() {
            return Ok(Vec::new());
        }
        let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
        commande.arg("-i").arg(chemin).args(LECTURE).arg("pipe:1");
        let mut cretes = Cretes::new(mesures.duree_s);
        executer_en_flux(commande, patience(mesures.duree_s), arret, None, &mut |morceau| {
            cretes.recevoir(morceau);
            Ok(())
        })?;
        Ok(cretes.hauteurs())
    }
}

struct Cretes {
    barres: Vec<u16>,
    barres_par_instant: f64,
    /// En échantillons, les deux côtés ensemble.
    place: u64,
    coupe: Vec<u8>,
}

impl Cretes {
    fn new(duree_s: f64) -> Self {
        Self { barres: vec![0; ONDE_BARRES], barres_par_instant: ONDE_BARRES as f64 / (duree_s * FREQUENCE), place: 0, coupe: Vec::new() }
    }

    /// Un morceau peut s'arrêter au milieu d'un échantillon. Ce qui dépasse la durée annoncée ne se dessine pas.
    fn recevoir(&mut self, morceau: &[u8]) {
        self.coupe.extend_from_slice(morceau);
        let (entiers, _) = self.coupe.as_chunks::<4>();
        for [a, b, c, d] in entiers {
            let force = i16::from_le_bytes([*a, *b]).unsigned_abs().max(i16::from_le_bytes([*c, *d]).unsigned_abs());
            if let Some(barre) = self.barres.get_mut((self.place as f64 * self.barres_par_instant) as usize) {
                *barre = force.max(*barre);
            }
            self.place += 1;
        }
        let lus = entiers.len() * 4;
        self.coupe.drain(..lus);
    }

    fn hauteurs(self) -> Vec<u8> {
        let plus_forte = self.barres.iter().copied().max().unwrap_or(0).max(1);
        self.barres.iter().map(|b| (f64::from(*b) * 255.0 / f64::from(plus_forte)).round() as u8).collect()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_echantillon_coupe_entre_deux_morceaux_reste_entier() {
        let son: Vec<u8> = (0..48_000_i32).flat_map(|i| [(i % 200) as i16, -((i % 300) as i16)]).flat_map(i16::to_le_bytes).collect();
        let lire = |taille: usize| {
            let mut cretes = Cretes::new(1.0);
            son.chunks(taille).for_each(|morceau| cretes.recevoir(morceau));
            cretes.hauteurs()
        };
        let entier = lire(son.len());
        assert!(entier.contains(&255) && [1, 3, 4097].iter().all(|taille| lire(*taille) == entier));
    }
}
