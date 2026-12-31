//! Ce que les écrans montrent de la bibliothèque. Les fiches se copient sous le verrou, les fichiers se regardent dehors.
use super::alertes::{alertes, aujourd_hui};
use super::credit::credit;
use super::fichiers::{fichier, present, preuve};
use super::{connu, usages};
use crate::atelier::Atelier;
use crate::medias::{empreinte_lue, empreinte_retenue, Image};
use crate::programmes::{arrete, Echec};
use crate::reconnaitre::affichable;
use crate::Regie;
use regie_formats::{Element, ElementDetail, ElementVu, Erreur, Evenement, Fiche, GenreTravail, Id, Rayon};
use std::path::{Path, PathBuf};

pub(crate) fn lister(regie: &Regie) -> Result<Vec<ElementVu>, Erreur> {
    let (racine, elements) = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let usages = usages::relever(atelier.fiches.par_id.values(), &atelier.montages);
        let elements: Vec<_> = atelier.elements.par_id.values().map(|e| (e.clone(), usages.get(&e.id).map_or(0, Vec::len))).collect();
        (atelier.racine.clone(), elements)
    };
    Ok(voir(regie, &racine, elements.iter().map(|(element, videos)| (element, *videos))))
}

/// Chaque élément avec le nombre de vidéos où il sert, tel que les écrans le montrent.
fn voir<'e>(regie: &Regie, racine: &Path, elements: impl Iterator<Item = (&'e Element, usize)>) -> Vec<ElementVu> {
    // Une fois pour toutes : la fenêtre ne lit que des chemins réels.
    let reelle = dunce::canonicalize(racine);
    let racine = reelle.as_deref().unwrap_or(racine);
    let ce_jour = aujourd_hui();
    let (mut vus, mut images, mut rangs) = (Vec::new(), Vec::new(), Vec::new());
    for (element, videos) in elements {
        let la = present(fichier(racine, element), element.octets);
        let alertes = alertes(element, la.is_some(), ce_jour);
        // En ligne, il n'est pas perdu ; mais le lire le téléchargerait sans qu'on l'ait demandé.
        let lisible = la.filter(|p| !p.en_ligne);
        let montrable = lisible.as_ref().filter(|p| element.rayon != Rayon::Image || affichable(&p.chemin));
        let adresse = montrable.map(|p| regie.medias.adresse_de(p.chemin.clone(), p.trace, Some(Evenement::Bibliotheque)));
        if let Some(image) = lisible.filter(|_| element.rayon == Rayon::Image) {
            images.push(Image { id: element.id.clone(), chemin: image.chemin, trace: image.trace });
            rangs.push(vus.len());
        }
        vus.push(ElementVu {
            id: element.id.clone(), rayon: element.rayon, titre: element.titre.clone(), auteur: element.auteur.clone(), etiquettes: element.etiquettes.clone(), licence: element.licence.as_ref().map(|l| l.licence),
            mesures: element.mesures.clone(), adresse, vignette: None, alertes, videos: videos as u32, cree_le: element.cree_le.clone(),
        });
    }
    for (rang, vignette) in rangs.into_iter().zip(regie.medias.connaitre_vignettes(images)) {
        vus[rang].vignette = vignette;
    }
    vus
}

/// Les morceaux qui servent dans une vidéo.
pub(crate) struct Morceaux {
    racine: PathBuf,
    elements: Vec<(Element, usize)>,
    /// Ceux que la bibliothèque n'a plus.
    pub retires: Vec<Id>,
}

impl Morceaux {
    pub(crate) fn de(atelier: &Atelier, fiche: &Fiche) -> Self {
        let usages = usages::relever(atelier.fiches.par_id.values(), &atelier.montages);
        let (mut elements, mut retires) = (Vec::new(), Vec::new());
        for id in fiche.musique.elements() {
            match atelier.elements.par_id.get(id) {
                Some(element) => elements.push((element.clone(), usages.get(id).map_or(0, Vec::len))),
                None => retires.push(id.clone()),
            }
        }
        Self { racine: atelier.racine.clone(), elements, retires }
    }

    pub(crate) fn voir(&self, regie: &Regie) -> Vec<ElementVu> {
        voir(regie, &self.racine, self.elements.iter().map(|(element, videos)| (element, *videos)))
    }

    /// Sous une vidéo, un morceau est toujours une œuvre modifiée. Deux morceaux au même crédit ne le disent qu'une fois.
    pub(crate) fn credits(&self) -> Vec<String> {
        let mut credits: Vec<String> = Vec::new();
        for phrase in self.elements.iter().filter_map(|(element, _)| credit(element, true)) {
            if !credits.contains(&phrase) {
                credits.push(phrase);
            }
        }
        credits
    }
}

pub(crate) fn detail(regie: &Regie, id: &Id) -> Result<ElementDetail, Erreur> {
    let (racine, element, videos) = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let element = connu(atelier, id)?.clone();
        (atelier.racine.clone(), element, usages::relever(atelier.fiches.par_id.values(), &atelier.montages).remove(id).unwrap_or_default())
    };
    let preuves_abimees = abimees(regie, &racine, &element)?;
    let vu = voir(regie, &racine, std::iter::once((&element, videos.len()))).remove(0);
    Ok(ElementDetail { vu, credit: credit(&element, false), element, videos, preuves_abimees })
}

/// Les preuves disparues, ou dont le contenu n'est plus celui qu'on avait ajouté. Relues seulement si elles ont bougé.
fn abimees(regie: &Regie, racine: &Path, element: &Element) -> Result<Vec<Id>, Erreur> {
    let (mut abimees, mut a_lire) = (Vec::new(), Vec::new());
    for connue in &element.preuves {
        match present(preuve(racine, &element.id, connue), connue.octets) {
            None => abimees.push(connue.id.clone()),
            // Rien ne dit qu'elle ait changé, et la relire la téléchargerait.
            Some(la) if la.en_ligne => {}
            Some(la) => match empreinte_retenue(&regie.medias.cache, &la.chemin, la.trace) {
                Some(lue) if lue == connue.empreinte => {}
                Some(_) => abimees.push(connue.id.clone()),
                None => a_lire.push((connue, la)),
            },
        }
    }
    if a_lire.is_empty() {
        return Ok(abimees);
    }
    regie.travaux.sur_place(GenreTravail::Mesurer, |suivi| {
        let total = a_lire.len() as f64;
        for (rang, (connue, la)) in a_lire.into_iter().enumerate() {
            match empreinte_lue(&regie.medias.cache, &la.chemin, la.trace, suivi.arret) {
                Ok(lue) if lue == connue.empreinte => {}
                Err(Echec::Arrete) => return Err(arrete()),
                Ok(_) | Err(_) => abimees.push(connue.id.clone()),
            }
            suivi.avancer((rang + 1) as f64 / total);
        }
        Ok(abimees)
    })
}
