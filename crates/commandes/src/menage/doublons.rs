//! Les fichiers au contenu identique : la taille, puis les deux bouts, puis tout le contenu.
use super::chercher::{noter, Vu};
use super::Menage;
use crate::medias::{empreinte_lue, empreinte_retenue, Medias};
use crate::programmes::{arrete, Echec};
use crate::reperes::repere;
use crate::sources::Trace;
use crate::travaux::Suivi;
use regie_formats::bornes::DOUBLON_OCTETS_MIN;
use regie_formats::{Erreur, Genre};
use std::collections::{BTreeMap, HashSet};

/// Ce qui partage la même clé, à deux au moins. `None` : ce fichier-là ne se compare pas.
fn par<C: Ord>(rangs: impl IntoIterator<Item = usize>, mut cle: impl FnMut(usize) -> Result<Option<C>, Erreur>) -> Result<Vec<Vec<usize>>, Erreur> {
    let mut groupes: BTreeMap<C, Vec<usize>> = BTreeMap::new();
    for rang in rangs {
        if let Some(cle) = cle(rang)? {
            groupes.entry(cle).or_default().push(rang);
        }
    }
    Ok(groupes.into_values().filter(|g| g.len() > 1).collect())
}

/// Les groupes, en rangs dans `vus`, et ceux qui ont changé pendant qu'on les lisait : à ne montrer nulle part.
pub(super) fn chercher(medias: &Medias, menage: &Menage, vus: &[Vu], incompletes: &mut Vec<String>, suivi: &Suivi<'_>) -> Result<(Vec<Vec<usize>>, HashSet<usize>), Erreur> {
    let media = |v: &Vu| matches!(v.genre, Genre::Video | Genre::Son | Genre::Image) && v.trace.octets >= DOUBLON_OCTETS_MIN;
    let tailles = par((0..vus.len()).filter(|i| media(&vus[*i])), |i| Ok(Some(vus[i].trace.octets)))?;
    let mut bouts = Vec::new();
    for taille in tailles {
        bouts.extend(par(taille, |i| {
            suivi.continuer()?;
            Ok(repere(&vus[i].reel).map_err(|_| noter(incompletes, &vus[i].nom_source)).ok().map(|r| r.bouts))
        })?);
    }
    let a_lire: u64 = bouts.iter().flatten().map(|i| vus[*i].trace.octets).sum();
    let (mut lus, mut changes, mut groupes) = (0, HashSet::new(), Vec::new());
    for groupe in bouts {
        groupes.extend(par(groupe, |i| {
            suivi.continuer()?;
            let Vu { reel, trace, nom_source, .. } = &vus[i];
            let lue = match empreinte_retenue(&medias.cache, reel, *trace) {
                Some(retenue) => Ok(retenue),
                None => {
                    menage.avant_de_lire();
                    empreinte_lue(&medias.cache, reel, *trace, suivi.arret)
                }
            };
            lus += trace.octets;
            suivi.avancer(lus as f64 / a_lire as f64);
            match lue {
                Err(Echec::Arrete) => Err(arrete()),
                Err(_) => {
                    noter(incompletes, nom_source);
                    Ok(None)
                }
                Ok(_) if reel.metadata().map(|m| Trace::new(&m)).ok() != Some(*trace) => {
                    changes.insert(i);
                    Ok(None)
                }
                Ok(lue) => Ok(Some(lue)),
            }
        })?);
    }
    Ok((groupes, changes))
}
