//! Recevoir un fichier dans la bibliothèque, hors du verrou : reconnu s'il y était, copié à côté sinon.
use super::chantier::Chantier;
use super::examiner::{verifier_le_contenu, Refus};
use super::fichiers::{dans, dossier, fichier, identifiant, present};
use crate::chemins::{morceau, Sorte};
use crate::erreurs::{disque, refus};
use crate::fabriques::empreinte;
use crate::fiches::{noms, sous_dossiers, Rangee};
use crate::medias::{Image, Medias};
use crate::sources::{dans_le_nuage, dupliquer, Depart, Trace};
use crate::travaux::Suivi;
use regie_formats::bornes::ELEMENTS_MAX;
use regie_formats::{CodeErreur, Element, Erreur, Id, Mesures, Rayon};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Un fichier dont l'élément n'existe pas encore.
pub(super) struct Neuf {
    pub depart: Depart,
    pub empreinte: String,
    pub mesures: Option<Mesures>,
    pub place: Place,
}

pub(super) enum Place {
    ACote(PathBuf),
    /// Resté là depuis un retrait, et vérifié : son nom.
    Restee(String),
}

pub(super) enum Recu {
    Neuf(Box<Neuf>),
    DejaLa,
    /// Son élément existe, mais son fichier était perdu ou abîmé : la copie qui le remplace.
    Retrouve(PathBuf),
}

pub(super) struct Reception<'r> {
    pub medias: &'r Medias,
    pub suivi: &'r Suivi<'r>,
    pub rayon: Rayon,
    pub racine: &'r Path,
    pub chantier: Chantier,
    pub connus: BTreeMap<Id, Element>,
    restes: BTreeMap<Id, Vec<(String, u64)>>,
    du_lot: BTreeSet<Id>,
    total: u64,
    faits: u64,
}

/// Les fichiers dont la fiche a été retirée, avec leur taille. Pas ceux rangés en ligne : les vérifier les téléchargerait.
fn restes(racine: &Path, connus: &BTreeMap<Id, Element>) -> Result<BTreeMap<Id, Vec<(String, u64)>>, Erreur> {
    let mut restes = BTreeMap::new();
    for id in sous_dossiers(racine, Element::DOSSIER)?.into_iter().filter(|id| !connus.contains_key(id)).take(ELEMENTS_MAX) {
        let relatif = dossier(&id);
        let noms = noms(&morceau(racine, &relatif, Sorte::Dossier)?)?;
        let taille = |nom: &String| dans(racine, &relatif, nom).ok()?.symlink_metadata().ok().filter(|m| m.is_file() && !dans_le_nuage(m)).map(|m| m.len());
        let fichiers = noms.into_iter().filter_map(|nom| taille(&nom).map(|octets| (nom, octets))).collect();
        restes.insert(id, fichiers);
    }
    Ok(restes)
}

impl<'r> Reception<'r> {
    pub(super) fn ouvrir(medias: &'r Medias, suivi: &'r Suivi<'r>, rayon: Rayon, racine: &'r Path, connus: BTreeMap<Id, Element>, total: u64) -> Result<Self, Erreur> {
        let chantier = Chantier::ouvrir(racine)?;
        Ok(Self { medias, suivi, rayon, racine, chantier, restes: restes(racine, &connus)?, connus, du_lot: BTreeSet::new(), total: total.max(1), faits: 0 })
    }

    pub(super) fn recevoir(&mut self, depart: Depart) -> Result<(Id, Recu), Refus> {
        let octets = depart.trace.octets;
        // De la taille d'un fichier qu'on a : le lire suffit peut-être, sans remplir le disque pour rien.
        if self.taille_connue(octets) {
            let empreinte = empreinte(&depart.chemin, self.suivi.arret).map_err(|e| e.dire("Ce fichier ne se lit pas."))?;
            if let Some((id, true)) = self.reconnaitre(&empreinte)? {
                self.avancer(octets)?;
                return Ok((id, Recu::DejaLa));
            }
            if let Some(nom) = self.reste(&empreinte, octets)? {
                self.avancer(octets)?;
                let chemin = dans(self.racine, &dossier(&identifiant(&empreinte)?), &nom)?;
                let trace = Trace::new(&chemin.metadata().map_err(disque)?);
                return self.neuf(depart, empreinte, Place::Restee(nom), chemin, trace);
            }
        }
        if self.connus.len() + self.du_lot.len() >= ELEMENTS_MAX {
            return Err(Refus::Tous(refus(CodeErreur::Plein, &Element::trop_nombreuses())));
        }
        let a_cote = self.chantier.a_cote();
        let recu = self.copier(depart, &a_cote);
        if !matches!(&recu, Ok((_, Recu::Neuf(_) | Recu::Retrouve(_)))) {
            // Tout de suite : cinq cents refus de 1 Go rempliraient le disque avant la fin du lot.
            crate::ecriture::retirer_temporaire(&a_cote);
        }
        recu
    }

    fn copier(&mut self, depart: Depart, a_cote: &Path) -> Result<(Id, Recu), Refus> {
        let mut calcul = Sha256::new();
        dupliquer(&depart, a_cote, |morceau| {
            calcul.update(morceau);
            self.avancer(morceau.len() as u64)
        })?;
        let empreinte = calcul.finalize().iter().map(|o| format!("{o:02x}")).collect::<String>();
        match self.reconnaitre(&empreinte)? {
            Some((id, true)) => Ok((id, Recu::DejaLa)),
            Some((id, false)) => Ok((id, Recu::Retrouve(a_cote.to_owned()))),
            // Elle prendra la date de l'original avec son nom.
            None => {
                let trace = depart.trace;
                self.neuf(depart, empreinte, Place::ACote(a_cote.to_owned()), a_cote.to_owned(), trace)
            }
        }
    }

    fn neuf(&mut self, depart: Depart, empreinte: String, place: Place, chemin: PathBuf, trace: Trace) -> Result<(Id, Recu), Refus> {
        let id = identifiant(&empreinte)?;
        let image = Image { id: id.clone(), chemin, trace };
        let mesures = verifier_le_contenu(self.medias, self.rayon, &depart, &image, self.suivi.arret)?;
        self.du_lot.insert(id.clone());
        Ok((id, Recu::Neuf(Box::new(Neuf { depart, empreinte, mesures, place }))))
    }

    fn avancer(&mut self, octets: u64) -> Result<(), Erreur> {
        self.faits += octets;
        self.suivi.avancer(self.faits as f64 / self.total as f64);
        self.suivi.continuer()
    }

    fn taille_connue(&self, octets: u64) -> bool {
        // `du_lot` ne porte pas les tailles : deux fois le même fichier dans un lot se copie deux fois, et n'entre qu'une.
        self.connus.values().any(|e| e.octets == octets) || self.restes.values().flatten().any(|(_, taille)| *taille == octets)
    }

    /// L'élément de cette empreinte, et si son fichier est là.
    fn reconnaitre(&self, empreinte: &str) -> Result<Option<(Id, bool)>, Erreur> {
        let id = identifiant(empreinte)?;
        if self.du_lot.contains(&id) {
            return Ok(Some((id, true)));
        }
        Ok(self.connus.get(&id).map(|element| (id, element.empreinte != empreinte || present(fichier(self.racine, element), element.octets).is_some())))
    }

    /// Un fichier resté là a pu changer depuis : il n'est repris que si c'est vraiment lui.
    fn reste(&self, attendue: &str, octets: u64) -> Result<Option<String>, Refus> {
        let id = identifiant(attendue)?;
        for (nom, _) in self.restes.get(&id).into_iter().flatten().filter(|(_, taille)| *taille == octets) {
            let lue = empreinte(&dans(self.racine, &dossier(&id), nom)?, self.suivi.arret).map_err(|e| e.dire("Ce fichier ne se lit pas."))?;
            if lue == attendue {
                return Ok(Some(nom.clone()));
            }
        }
        Ok(None)
    }
}
