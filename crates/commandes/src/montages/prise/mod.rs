//! Une prise de voix : la page ouvre le micro et envoie ce qu'il rend, par morceaux ; Régie le garde de côté jusqu'à ce qu'elle soit
//! finie, ou abandonnée.
mod poser;

pub(crate) use poser::finir;
#[cfg(test)]
pub(crate) use poser::{finir_sur_place, lancer, preparer};

use super::son_apporte::montage;
use crate::ecriture::{pas, prive, retirer_temporaire};
use crate::erreurs::{disque, refus};
use crate::horloge::{maintenant, nouvel_id};
use crate::pose::place;
use crate::Regie;
use regie_formats::bornes::{ENVOI_OCTETS, PRISE_OCTETS, PRISE_S};
use regie_formats::{CodeErreur, Erreur, Fait, Id, PriseEnCours};
use regie_langues::dit;
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// Ce que le micro rend, le temps d'une prise. Vidé à l'ouverture de Régie.
const PROVISOIRES: &str = "prises";
/// 48 000 fois par seconde, deux octets.
const WAV_OCTETS: u64 = PRISE_S as u64 * 96_000;

pub(crate) fn provisoires(donnees: &Path) -> PathBuf {
    donnees.join(PROVISOIRES)
}

/// Un fichier qui part avec ce qui s'en sert.
struct Provisoire(PathBuf);

impl Drop for Provisoire {
    fn drop(&mut self) {
        retirer_temporaire(&self.0);
    }
}

struct Prise {
    id: Id,
    /// Quand le micro s'est ouvert.
    le: String,
    fichier: File,
    /// Tout ce qui est avant est écrit.
    fin: u64,
    chemin: Provisoire,
}

/// Celle qui s'enregistre, ou qu'on n'a pas su ranger. Une seule : la page rechargée n'en laisse pas derrière elle.
#[derive(Default)]
pub(crate) struct Prises(Mutex<Option<Prise>>);

fn plus_la() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Cette prise de voix n'est plus là. Recommence l'enregistrement."))
}

impl Prises {
    fn tenue(&self) -> MutexGuard<'_, Option<Prise>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Un morceau, à sa place. Jamais de trou : il ne s'entendrait qu'une fois la prise finie.
    pub(crate) fn recevoir(&self, prise: &str, place: u64, octets: &[u8]) -> Result<(), Erreur> {
        let mut tenue = self.tenue();
        let prise = tenue.as_mut().filter(|p| p.id.as_str() == prise).ok_or_else(plus_la)?;
        let apres = place.checked_add(octets.len() as u64).filter(|apres| place <= prise.fin && *apres <= PRISE_OCTETS && octets.len() <= ENVOI_OCTETS);
        let apres = apres.ok_or_else(|| refus(CodeErreur::HorsLimites, dit!("Ce morceau d'enregistrement n'est pas celui que Régie attend.")))?;
        pas().and_then(|()| prise.fichier.seek(SeekFrom::Start(place))).and_then(|_| prise.fichier.write_all(octets)).map_err(disque)?;
        prise.fin = prise.fin.max(apres);
        Ok(())
    }

    pub(crate) fn abandonner(&self, prise: &Id) -> Result<Fait, Erreur> {
        self.sortir(prise).map(|_partie| Fait { action: None })
    }

    pub(crate) fn vider(&self) {
        self.tenue().take();
    }

    fn sortir(&self, prise: &Id) -> Result<Prise, Erreur> {
        self.tenue().take_if(|p| p.id == *prise).ok_or_else(plus_la)
    }

    /// Celle qu'on n'a pas su ranger attend qu'on recommence, sauf si une autre s'enregistre déjà.
    fn rendre(&self, prise: Prise) {
        self.tenue().get_or_insert(prise);
    }
}

/// Le temps d'être rangée. Lâchée avant de l'être, même sans que son tour soit venu, la prise retourne attendre : l'utilisateur ne
/// redira pas ce qu'il a déjà dit.
struct Sortie {
    prises: Arc<Prises>,
    prise: Option<Prise>,
}

impl Drop for Sortie {
    fn drop(&mut self) {
        if let Some(prise) = self.prise.take() {
            self.prises.rendre(prise);
        }
    }
}

pub(crate) fn commencer(regie: &Regie, video: &Id) -> Result<PriseEnCours, Erreur> {
    regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
    let racine = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        montage(atelier, video)?;
        atelier.racine.clone()
    };
    let dossier = provisoires(&regie.lieux.donnees);
    std::fs::create_dir_all(&dossier).map_err(disque)?;
    // Avant de parler : manquer de place à la fin ferait perdre la prise. Ce que le micro rend est compressé, plus petit que le WAV.
    place::verifier(&[(&dossier, 2 * WAV_OCTETS), (&racine, WAV_OCTETS)])?;
    let id = nouvel_id();
    let chemin = Provisoire(dossier.join(id.as_str()));
    let fichier = pas().and_then(|()| prive().create_new(true).open(&chemin.0)).map_err(disque)?;
    *regie.prises.tenue() = Some(Prise { id: id.clone(), le: maintenant(), fichier, fin: 0, chemin });
    Ok(PriseEnCours { adresse: format!("prise/{id}"), prise: id })
}
