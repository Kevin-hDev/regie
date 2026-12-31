//! Les fichiers venus d'ailleurs, copiés dans le dossier « médias » de la vidéo : sous un nom caché d'abord, sous le leur une
//! fois le montage relu. Rien n'en reste si l'ajout ne va pas au bout.
use crate::ecriture::{effacer_les_restes, nom_a_cote, retirer_temporaire};
use crate::erreurs::{disque, refus};
use crate::sources::{cloner, nommer, Depart, MARQUE_MEDIAS, MEDIAS};
use crate::travaux::Suivi;
use regie_formats::{CodeErreur, Element, Erreur, Genre, MediaMontage, OrigineMedia};
use regie_langues::dit;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Apportes {
    dossier: PathBuf,
    dossier_cree: bool,
    marque_creee: bool,
    /// Ce qui est posé sur le disque, à côté puis sous son nom.
    poses: Vec<PathBuf>,
    garder: bool,
}

impl Drop for Apportes {
    fn drop(&mut self) {
        if self.garder {
            return;
        }
        self.poses.iter().for_each(|p| retirer_temporaire(p));
        if self.marque_creee {
            retirer_temporaire(&self.dossier.join(MARQUE_MEDIAS));
        }
        // Vide seulement : sinon il reste, et c'est voulu.
        if self.dossier_cree {
            let _ = fs::remove_dir(&self.dossier);
        }
    }
}

/// Le dossier « médias » sous `parent`, sans le créer. Refusé s'il est à l'utilisateur : ses fichiers ne seraient plus relevés.
pub(super) fn dossier(parent: &Path) -> Result<PathBuf, Erreur> {
    let dossier = parent.join(MEDIAS);
    let a_lui = || refus(CodeErreur::DemandeInvalide, dit!("Il y a déjà un dossier « médias » à toi à côté de cette vidéo. Renomme-le, puis recommence."));
    match dossier.symlink_metadata() {
        Ok(infos) if infos.is_dir() && (dossier.join(MARQUE_MEDIAS).is_file() || fs::read_dir(&dossier).map_err(disque)?.next().is_none()) => Ok(dossier),
        Ok(_) => Err(a_lui()),
        Err(panne) if panne.kind() == ErrorKind::NotFound => Ok(dossier),
        Err(panne) => Err(disque(panne)),
    }
}

impl Apportes {
    /// Chacun entier sous un nom caché. `suivi.continuer` entre deux, et pendant les gros.
    pub(super) fn copier(dossier: PathBuf, departs: &[&Depart], suivi: &Suivi<'_>) -> Result<Self, Erreur> {
        let mut apportes = Self::default();
        apportes.dossier = dossier;
        match fs::create_dir(&apportes.dossier) {
            Ok(()) => apportes.dossier_cree = true,
            Err(panne) if panne.kind() == ErrorKind::AlreadyExists => {}
            Err(panne) => return Err(disque(panne)),
        }
        let marque = apportes.dossier.join(MARQUE_MEDIAS);
        if !marque.is_file() {
            File::create_new(&marque).map_err(disque)?;
            apportes.marque_creee = true;
        }
        effacer_les_restes(&apportes.dossier).map_err(disque)?;
        for depart in departs {
            suivi.continuer()?;
            apportes.poses.push(nom_a_cote(&apportes.dossier));
            cloner(depart, &apportes.poses[apportes.poses.len() - 1], |_| suivi.continuer())?;
        }
        suivi.continuer()?;
        Ok(apportes)
    }

    /// Le `rang`-ième prend son nom, ou le premier libre.
    pub(super) fn nommer(&mut self, rang: usize, depart: &Depart) -> Result<PathBuf, Erreur> {
        let posee = nommer(depart, &self.poses[rang], &self.dossier, |_| false).map_err(disque)?;
        self.poses[rang].clone_from(&posee);
        Ok(posee)
    }

    /// Le montage les a pris.
    pub(super) fn garder(&mut self) {
        self.garder = true;
    }
}

/// Un son de la bibliothèque, tel qu'un montage le garde.
pub(in crate::montages) fn media_de(element: &Element) -> Result<MediaMontage, Erreur> {
    let mesures = element.mesures.clone().ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Régie ne connaît pas la durée de ce son. Retire-le de la bibliothèque, ajoute-le de nouveau, puis recommence.")))?;
    Ok(MediaMontage { id: element.id.clone(), origine: OrigineMedia::Bibliotheque {}, nom: element.titre.clone(), genre: Genre::Son, mesures })
}
