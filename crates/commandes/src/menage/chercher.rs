//! La recherche : relever les sources, trouver les doublons et les oubliés. Un travail, sans verrou tenu pendant une lecture.
use super::doublons;
use super::proteges::{cites, identite, Identite, Proteges};
use super::{Bilan, Menage, Trouve};
use crate::etat::{self, Etat, Racines};
use crate::horloge::{date_de, maintenant};
use crate::medias::Medias;
use crate::reconnaitre::genre;
use crate::sources::{relever, Trace, ENTREES_MAX, NIVEAUX_MAX};
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::bornes::{MENAGE_MAX, OUBLIE_JOURS, OUBLIE_OCTETS_MIN, DOUBLON_OCTETS_MIN};
use regie_formats::{Cible, Erreur, FichierTrouve, Genre, GenreTravail, Id, Travail};
use std::cmp::Reverse;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// Un fichier relevé, assez gros pour intéresser.
pub(super) struct Vu {
    source: Id,
    pub nom_source: String,
    chemin: String,
    pub genre: Genre,
    pub trace: Trace,
    pub reel: PathBuf,
    identite: Identite,
}

struct Contexte {
    etat: Arc<Mutex<Etat>>,
    donnees: PathBuf,
    medias: Arc<Medias>,
    menage: Arc<Menage>,
}

/// Une source n'est dite qu'une fois.
pub(super) fn noter(incompletes: &mut Vec<String>, source: &str) {
    if !incompletes.iter().any(|s| s == source) {
        incompletes.push(source.to_owned());
    }
}

pub(crate) fn chercher(regie: &Regie) -> Result<Travail, Erreur> {
    // Sans atelier, le refus est dit tout de suite.
    regie.etat()?.atelier(&regie.lieux.donnees)?;
    let contexte = Contexte { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), medias: Arc::clone(&regie.medias), menage: Arc::clone(&regie.menage) };
    regie.travaux.lancer(GenreTravail::Menage, None, Some("menage".into()), move |suivi| mener(&contexte, suivi).map(|()| None))
}

fn mener(contexte: &Contexte, suivi: &Suivi<'_>) -> Result<(), Erreur> {
    let (racine, sources, liste) = {
        let mut etat = etat::ouvrir(&contexte.etat)?;
        let sources = etat.sources();
        let atelier = etat.atelier(&contexte.donnees)?;
        let liste: Vec<(Id, String)> = atelier.fiche.sources.iter().map(|s| (s.id.clone(), s.nom.clone())).collect();
        (atelier.racine.clone(), sources, liste)
    };
    let mut sources_lues = Racines::new(sources);
    let mut incompletes = Vec::new();
    let vus = relever_tout(&liste, &mut sources_lues, &mut incompletes, suivi)?;
    let (mut groupes, mut changes) = doublons::chercher(&contexte.medias, &contexte.menage, &vus, &mut incompletes, suivi)?;
    // Rien ne se jette entre ce dernier regard et l'écriture du bilan.
    let _geste = contexte.menage.geste.lock().unwrap_or_else(|e| e.into_inner());
    ecarter_les_partis(&vus, &mut groupes, &mut changes);
    // Les fiches telles qu'elles sont après les lectures, qui peuvent durer.
    let cites = {
        let mut etat = etat::ouvrir(&contexte.etat)?;
        let atelier = etat.atelier(&contexte.donnees)?;
        if atelier.racine != racine {
            return Ok(());
        }
        cites(atelier.fiches.par_id.values())
    };
    let bilan = assembler(racine.clone(), vus, groupes, changes, &Proteges::new(cites, &mut sources_lues), incompletes);
    suivi.continuer()?;
    *contexte.menage.bilan_de(&racine) = Some(bilan);
    Ok(())
}

/// Ce qui a été jeté ou déplacé pendant les lectures.
fn ecarter_les_partis(vus: &[Vu], groupes: &mut Vec<Vec<usize>>, changes: &mut HashSet<usize>) {
    let partis: HashSet<usize> = vus.iter().enumerate().filter(|(_, v)| v.reel.symlink_metadata().is_err()).map(|(rang, _)| rang).collect();
    groupes.iter_mut().for_each(|g| g.retain(|rang| !partis.contains(rang)));
    groupes.retain(|g| g.len() > 1);
    changes.extend(partis);
}

fn relever_tout(liste: &[(Id, String)], racines: &mut Racines, incompletes: &mut Vec<String>, suivi: &Suivi<'_>) -> Result<Vec<Vu>, Erreur> {
    let (mut vus, mut deja) = (Vec::new(), HashSet::new());
    for (source, nom_source) in liste {
        suivi.continuer()?;
        let Some(racine) = racines.de(source) else {
            noter(incompletes, nom_source);
            continue;
        };
        let Ok(releve) = relever(racine, racine, NIVEAUX_MAX, ENTREES_MAX) else {
            noter(incompletes, nom_source);
            continue;
        };
        if releve.tronque {
            noter(incompletes, nom_source);
        }
        for fichier in releve.fichiers {
            if fichier.genre == Genre::Texte || fichier.octets < DOUBLON_OCTETS_MIN {
                continue;
            }
            let reel = racine.join(&fichier.chemin);
            let Some(identite) = identite(&reel).filter(|_| !fichier.nuage) else {
                noter(incompletes, nom_source);
                continue;
            };
            // Deux sources qui se recouvrent, ou deux noms du même fichier : un seul fichier. Copie hors Unix seulement.
            #[allow(clippy::clone_on_copy)]
            if !deja.insert(identite.clone()) {
                continue;
            }
            if vus.len() == ENTREES_MAX {
                noter(incompletes, nom_source);
                break;
            }
            let trace = Trace { octets: fichier.octets, modifie: fichier.modifie };
            vus.push(Vu { source: source.clone(), nom_source: nom_source.clone(), genre: genre(&reel), chemin: fichier.chemin, trace, reel, identite });
        }
    }
    Ok(vus)
}

fn trouve(vu: &Vu, proteges: &Proteges) -> Trouve {
    let (dossiers, nom) = vu.chemin.rsplit_once('/').unwrap_or(("", &vu.chemin));
    let place = std::iter::once(vu.nom_source.as_str()).chain(dossiers.split('/').filter(|d| !d.is_empty())).collect::<Vec<_>>().join(" / ");
    let fichier = Cible::Source { source: vu.source.clone(), chemin: vu.chemin.clone() };
    let utilise_par = proteges.titre(&vu.source, &vu.chemin, &vu.reel, &vu.identite).map(Into::into);
    let montre = FichierTrouve { fichier, nom: nom.into(), place, genre: vu.genre, octets: vu.trace.octets, modifie_le: date_de(vu.trace.modifie), utilise_par };
    Trouve { vu: montre, trace: vu.trace }
}

/// La place qu'on peut reprendre à un groupe : ses exemplaires libres, moins celui qui doit rester.
fn a_reprendre(groupe: &[Trouve]) -> u64 {
    let libres = groupe.iter().filter(|t| t.vu.utilise_par.is_none()).count();
    let jetables = if libres == groupe.len() { libres.saturating_sub(1) } else { libres };
    groupe.first().map_or(0, |t| t.vu.octets) * jetables as u64
}

fn assembler(racine: PathBuf, vus: Vec<Vu>, groupes: Vec<Vec<usize>>, changes: HashSet<usize>, proteges: &Proteges, incompletes: Vec<String>) -> Bilan {
    // En double, montré ou non : la règle du dernier exemplaire ne vaut que dans un groupe.
    let en_double: HashSet<usize> = groupes.iter().flatten().copied().collect();
    let mut doublons: Vec<Vec<Trouve>> = groupes.iter().map(|g| g.iter().map(|i| trouve(&vus[*i], proteges)).collect()).collect();
    doublons.retain(|g| g.iter().any(|t| t.vu.utilise_par.is_none()));
    doublons.sort_by_key(|g| Reverse(a_reprendre(g)));
    let vieux = |v: &Vu| SystemTime::now().duration_since(v.trace.modifie).is_ok_and(|age| age > Duration::from_secs(u64::from(OUBLIE_JOURS) * 86_400));
    let mut oublies: Vec<Trouve> = vus
        .iter()
        .enumerate()
        .filter(|(i, v)| v.trace.octets >= OUBLIE_OCTETS_MIN && vieux(v) && !en_double.contains(i) && !changes.contains(i))
        .map(|(_, v)| trouve(v, proteges))
        .filter(|t| t.vu.utilise_par.is_none())
        .collect();
    oublies.sort_by_key(|t| Reverse(t.vu.octets));
    let (mut place, mut tronque) = (MENAGE_MAX, false);
    for groupe in &mut doublons {
        // Un groupe d'un seul ne se montre pas.
        let gardes = if place < 2 { 0 } else { groupe.len().min(place) };
        tronque |= gardes < groupe.len();
        groupe.truncate(gardes);
        place -= gardes;
    }
    doublons.retain(|g| !g.is_empty());
    tronque |= oublies.len() > place;
    oublies.truncate(place);
    Bilan { racine, fait_le: maintenant(), doublons, oublies, incompletes, tronque }
}
