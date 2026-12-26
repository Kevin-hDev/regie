//! Ce qu'on pose dans la bibliothèque avant que sa fiche soit écrite, repris si elle ne l'est pas.
use super::fichiers::{dans, dossier, dossier_des_preuves, fichier, Pris};
use crate::atelier::{creer, lieu, rayons};
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{effacer_dossier, effacer_les_restes, nom_a_cote, pas, retirer_temporaire};
use crate::erreurs::{disque, remettre};
use crate::fiches::Rangee;
use crate::sources::{nommer, nommer_libre, Depart};
use regie_formats::{Element, Erreur, Id, Rayon};
use std::fs;
use std::path::{Path, PathBuf};

pub(super) struct Chantier {
    racine: PathBuf,
    copies: PathBuf,
    a_cote: Vec<PathBuf>,
    poses: Vec<PathBuf>,
    dossiers: Vec<PathBuf>,
}

impl Chantier {
    pub(super) fn ouvrir(racine: &Path) -> Result<Self, Erreur> {
        let copies = morceau(racine, Element::DOSSIER, Sorte::Dossier)?;
        fs::create_dir_all(&copies).and_then(|()| effacer_les_restes(&copies)).map_err(disque)?;
        Ok(Self { racine: racine.to_owned(), copies, a_cote: Vec::new(), poses: Vec::new(), dossiers: Vec::new() })
    }

    /// Un nom caché où copier ; ce qui s'y trouve encore à la fin est effacé.
    pub(super) fn a_cote(&mut self) -> PathBuf {
        let a_cote = nom_a_cote(&self.copies);
        self.a_cote.push(a_cote.clone());
        a_cote
    }

    /// Un dossier des notes de la bibliothèque, créé au besoin.
    pub(super) fn dossier(&mut self, relatif: &str) -> Result<PathBuf, Erreur> {
        let place = morceau(&self.racine, relatif, Sorte::Dossier)?;
        if !place.is_dir() {
            pas().and_then(|()| fs::create_dir(&place)).map_err(disque)?;
            self.dossiers.push(place.clone());
        }
        Ok(place)
    }

    fn rayon(&self, rayon: Rayon) -> Result<PathBuf, Erreur> {
        rayons(rayon).next().map_or_else(|| Err(disque(std::io::ErrorKind::NotFound.into())), |dossier| creer(lieu(&self.racine), &dossier))
    }

    /// Donne à la copie le nom de l'original dans son rayon, ou le premier libre. Rend celui qu'elle a eu.
    pub(super) fn nommer(&mut self, rayon: Rayon, depart: &Depart, a_cote: &Path, pris: &Pris) -> Result<String, Erreur> {
        let dossier = self.rayon(rayon)?;
        let place = pas().and_then(|()| nommer(depart, a_cote, &dossier, |nom| pris.contient(nom))).map_err(disque)?;
        let nom = nom_de(&place);
        self.poses.push(place);
        Ok(nom)
    }

    /// Remet la copie vérifiée d'un fichier perdu, et rend son nom. Un autre a pu prendre la place, ou l'utilisateur modifier le
    /// sien : elle se pose alors à côté, sous le premier nom libre.
    pub(super) fn remettre(&mut self, element: &Element, a_cote: &Path, pris: &Pris) -> Result<String, Erreur> {
        // Une fiche forgée ne choisit pas où il s'écrit.
        fichier(&self.racine, element)?;
        let dossier = self.rayon(element.rayon)?;
        let place = pas().and_then(|()| nommer_libre(a_cote, &element.fichier, &dossier, |nom| nom != element.fichier && pris.contient(nom))).map_err(disque)?;
        let nom = nom_de(&place);
        // Sous son nom, elle est bonne quoi qu'il arrive à la fiche : elle reste.
        if nom != element.fichier {
            self.poses.push(place);
        }
        Ok(nom)
    }

    /// Une preuve prend le nom de son empreinte : ce qui le porte déjà est elle, ou une copie abîmée d'elle.
    pub(super) fn poser_preuve(&mut self, element: &Id, nom: &str, a_cote: &Path) -> Result<(), Erreur> {
        self.dossier(&dossier(element))?;
        self.dossier(&dossier_des_preuves(element))?;
        let place = dans(&self.racine, &dossier_des_preuves(element), nom)?;
        let remplacee = place.is_file();
        pas().and_then(|()| fs::rename(a_cote, &place)).map_err(disque)?;
        // Une fiche la désigne peut-être déjà : la reprendre la perdrait.
        if !remplacee {
            self.poses.push(place);
        }
        Ok(())
    }

    /// La fiche qui les désigne est écrite, ou le sera.
    pub(super) fn garder(&mut self) {
        self.poses.clear();
        self.dossiers.clear();
    }
}

fn nom_de(place: &Path) -> String {
    place.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

impl Drop for Chantier {
    fn drop(&mut self) {
        self.a_cote.iter().chain(&self.poses).for_each(|c| retirer_temporaire(c));
        for dossier in self.dossiers.iter().rev() {
            if let Err(reste) = effacer_dossier(dossier) {
                remettre(reste.kind());
            }
        }
    }
}
