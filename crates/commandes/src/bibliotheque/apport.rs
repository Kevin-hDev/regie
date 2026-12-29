//! Un son que Régie apporte elle-même, une prise de voix ou un bruitage livré : copié hors du verrou, puis inscrit par le geste qui
//! s'en sert, d'un seul coup avec lui.
use super::ajouter::inscrit;
use super::examiner::{self, recevable, Refus};
use super::fichiers::Pris;
use super::recevoir::{Reception, Recu};
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::historique::Changement;
use crate::medias::Medias;
use crate::noms::nettoyer;
use crate::sources::Depart;
use crate::travaux::Suivi;
use regie_formats::{CodeErreur, Element, Erreur, Id, Rayon};
use regie_langues::dit;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) struct Apport<'r> {
    reception: Reception<'r>,
    id: Id,
    recu: Recu,
    nom: String,
}

/// Un fichier choisi seul, pour ce qui se range ailleurs que dans la bibliothèque.
pub(crate) fn lisible(chemin: PathBuf, max: u64) -> Result<Depart, Erreur> {
    examiner::lisible(chemin, max).map_err(Refus::seul)
}

impl<'r> Apport<'r> {
    /// `chemin` : un fichier à Régie. `nom` : celui qu'il prend dans son rayon.
    pub(crate) fn recevoir(medias: &'r Medias, suivi: &'r Suivi<'r>, rayon: Rayon, racine: &'r Path, connus: BTreeMap<Id, Element>, chemin: PathBuf, nom: &str) -> Result<Self, Erreur> {
        let mut depart = recevable(chemin, rayon).map_err(Refus::seul)?;
        depart.nom = nettoyer(nom);
        let mut reception = Reception::ouvrir(medias, suivi, rayon, racine, connus, depart.trace.octets)?;
        let nom = depart.nom.clone();
        let (id, recu) = reception.recevoir(depart).map_err(Refus::seul)?;
        Ok(Self { reception, id, recu, nom })
    }

    /// L'élément, et ce que sa fiche change. `habiller` : un élément qui naît seulement ; celui qui y est déjà garde ses notes.
    pub(crate) fn inscrire(self, atelier: &Atelier, habiller: impl FnOnce(&mut Element)) -> Result<(Element, Option<Changement>, Pose<'r>), Erreur> {
        let Self { mut reception, id, recu, nom } = self;
        let pris = Pris::par(&atelier.elements.par_id);
        let avant = atelier.elements.par_id.get(&id);
        let apres = match (recu, avant) {
            (Recu::Neuf(neuf), None) => {
                let mut element = inscrit(&mut reception, &id, *neuf, &nom, &pris)?;
                habiller(&mut element);
                element
            }
            (Recu::Retrouve(copie), Some(element)) if !reception.toujours_la(element)? => Element { fichier: reception.chantier.remettre(element, &copie, &pris)?, ..element.clone() },
            (_, Some(element)) => element.clone(),
            (_, None) => return Err(refus(CodeErreur::ChangeAilleurs, dit!("Il a été retiré de la bibliothèque pendant l'ajout. Ajoute-le à nouveau."))),
        };
        let changement = (avant != Some(&apres)).then(|| Changement::Element(id, Some(Box::new(apres.clone()))));
        Ok((apres, changement, Pose(reception)))
    }
}

/// Lâchée sans être gardée, ce qui vient d'être posé dans la bibliothèque repart.
pub(crate) struct Pose<'r>(Reception<'r>);

impl Pose<'_> {
    pub(crate) fn garder(&mut self) {
        self.0.chantier.garder();
    }
}
