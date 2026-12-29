//! Ajouter des sons ou des images : copiés hors du verrou, inscrits ensuite en une seule action.
use regie_langues::dit;
use super::examiner::{recevable, Refus};
use super::fichiers::Pris;
use crate::noms::nettoyer;
use super::recevoir::{Neuf, Place, Reception, Recu};
use crate::ecriture::pas;
use crate::erreurs::{disque, refus};
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::horloge::maintenant;
use crate::reconnaitre::titre;
use crate::Regie;
use regie_formats::{AjoutElements, CodeErreur, Element, Erreur, Evenement, GenreTravail, Id, Rayon, Refuse};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

struct Arrivee {
    /// Celui que l'utilisateur connaît.
    nom: String,
    id: Id,
    recu: Recu,
}

pub(crate) fn ajouter(regie: &Regie, rayon: Rayon, lieux: &[String]) -> Result<AjoutElements, Erreur> {
    let (chemins, racine, connus) = {
        let mut etat = regie.etat()?;
        let chemins = lieux.iter().map(|l| etat.autorisations.exiger(l)).collect::<Result<Vec<_>, _>>()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        (chemins, atelier.racine.clone(), atelier.elements.par_id.clone())
    };
    recevoir_tous(regie, rayon, chemins, Vec::new(), racine, connus)
}

/// `chemins` : permis ou déjà vérifiés, liens résolus. `ecartes` : ceux qu'on sait déjà ne pas pouvoir prendre.
pub(super) fn recevoir_tous(regie: &Regie, rayon: Rayon, chemins: Vec<PathBuf>, ecartes: Vec<(String, Refus)>, racine: PathBuf, connus: BTreeMap<Id, Element>) -> Result<AjoutElements, Erreur> {
    let mut refuses = ecartes.into_iter().map(|(nom, ecarte)| ecarter(nom, ecarte)).collect::<Result<Vec<_>, _>>()?;
    let (mut departs, mut vus) = (Vec::new(), BTreeSet::new());
    for chemin in chemins.into_iter().filter(|c| vus.insert(c.clone())) {
        let nom = chemin.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match recevable(chemin, rayon) {
            Ok(depart) => departs.push((nom, depart)),
            Err(ecarte) => refuses.push(ecarter(nom, ecarte)?),
        }
    }
    if departs.is_empty() {
        return Ok(AjoutElements { action: None, ajoutes: Vec::new(), deja_la: Vec::new(), refuses });
    }
    let total = departs.iter().map(|(_, d)| d.trace.octets).sum();
    regie.travaux.sur_place(GenreTravail::Copie, |suivi| {
        let mut reception = Reception::ouvrir(&regie.medias, suivi, rayon, &racine, connus, total)?;
        let mut arrivees = Vec::with_capacity(departs.len());
        for (nom, mut depart) in departs {
            depart.nom = nettoyer(&depart.nom);
            match reception.recevoir(depart) {
                Ok((id, recu)) => arrivees.push(Arrivee { nom, id, recu }),
                Err(ecarte) => refuses.push(ecarter(nom, ecarte)?),
            }
        }
        ranger(regie, reception, arrivees, refuses)
    })
}

fn ecarter(nom: String, ecarte: Refus) -> Result<Refuse, Erreur> {
    match ecarte {
        Refus::Lui(message) => Ok(Refuse { nom, message }),
        Refus::Tous(erreur) => Err(erreur),
    }
}

fn ranger(regie: &Regie, mut reception: Reception<'_>, arrivees: Vec<Arrivee>, mut refuses: Vec<Refuse>) -> Result<AjoutElements, Erreur> {
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    if atelier.racine != reception.racine {
        return Err(refus(CodeErreur::ChangeAilleurs, dit!("Tu as changé de dossier de Régie pendant la copie. Ajoute à nouveau tes fichiers.")));
    }
    let pris = Pris::par(&atelier.elements.par_id);
    let (mut changements, mut ajoutes, mut deja_la, mut retrouves) = (Vec::new(), Vec::new(), Vec::new(), 0);
    for Arrivee { nom, id, recu } in arrivees {
        let connu = atelier.elements.par_id.get(&id);
        match (recu, connu) {
            (Recu::Neuf(neuf), None) => {
                changements.push(Changement::Element(id.clone(), Some(Box::new(inscrit(&mut reception, &id, *neuf, &nom, &pris)?))));
                ajoutes.push(id);
            }
            (Recu::Retrouve(copie), Some(element)) => {
                if !reception.toujours_la(element)? {
                    let fichier = reception.chantier.remettre(element, &copie, &pris)?;
                    if fichier != element.fichier {
                        changements.push(Changement::Element(id.clone(), Some(Box::new(Element { fichier, ..element.clone() }))));
                    }
                    retrouves += 1;
                }
                deja_la.push(id);
            }
            // Ajouté par une autre fenêtre pendant la copie, ou plus haut dans le même lot.
            (_, Some(_)) => deja_la.push(id),
            (Recu::DejaLa, None) if ajoutes.contains(&id) => deja_la.push(id),
            (Recu::DejaLa | Recu::Retrouve(_), None) => refuses.push(Refuse { nom, message: dit!("Il a été retiré de la bibliothèque pendant l'ajout. Ajoute-le à nouveau.").into() }),
        }
    }
    let mut action = None;
    if !changements.is_empty() {
        let quoi = if ajoutes.is_empty() { dit!("Fichier retrouvé").into() } else { super::ajoutes(Some(reception.rayon), ajoutes.len()) };
        let inscrite = inscrire(atelier, Entree::nouvelle(quoi, None, Vec::new()), changements);
        // Même si l'écriture des fiches s'est arrêtée au milieu : elles se finiront, et leurs fichiers doivent être là.
        if inscrite.is_ok() || en_suspens(atelier) {
            reception.chantier.garder();
        }
        action = inscrite?;
    }
    if !ajoutes.is_empty() || retrouves > 0 {
        etat.annonces.push(Evenement::Bibliotheque);
    }
    regie.medias.reprendre_les_vignettes();
    Ok(AjoutElements { action, ajoutes, deja_la, refuses })
}

pub(super) fn inscrit(reception: &mut Reception<'_>, id: &Id, neuf: Neuf, nom: &str, pris: &Pris) -> Result<Element, Erreur> {
    pas().map_err(disque)?;
    let range = match &neuf.place {
        Place::Restee(nom) => nom.clone(),
        Place::ACote(a_cote) => reception.chantier.nommer(reception.rayon, &neuf.depart, a_cote, pris)?,
    };
    let le = maintenant();
    Ok(Element {
        version: reception.rayon.version(), id: id.clone(), revision: 0, rayon: reception.rayon, titre: titre(&Path::new(nom).file_stem().unwrap_or_default().to_string_lossy()), auteur: String::new(), lien: String::new(),
        fichier: range, empreinte: neuf.empreinte, octets: neuf.depart.trace.octets, mesures: neuf.mesures, licence: None, credit: String::new(), etiquettes: BTreeSet::new(), content_id: Default::default(),
        preuves: Vec::new(), reclamations: Vec::new(), cree_le: le.clone(), modifie_le: le,
    })
}
