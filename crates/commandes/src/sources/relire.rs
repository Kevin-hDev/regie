//! Regarder ce qui a bougé dans les dossiers. Le relevé et les repères se lisent hors du verrou ; les fiches se
//! remettent en face sous le verrou, d'après leur état du moment.
use regie_langues::dit;
use super::ajouter::RIEN;
use super::copies;
use super::rapprocher::{rapprocher, Rapproche};
use super::releve::{relever_source, Releve, Trace};
use super::reperes::Reperes;
use super::terrain::Terrain;
use super::{lieux, sons};
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::historique::{inscrire, noter_reperes, Changement, Entree};
use crate::montages::{self, Monte};
use crate::Regie;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{Bilan, CodeErreur, Erreur, Evenement, Fiche, Id, Source};
use std::path::{Path, PathBuf};

/// Un autre ordinateur qui écrit sans arrêt finirait par l'emporter : on le dit alors.
const ESSAIS: usize = 3;

/// Une source, son dossier s'il est là, ses fiches et ce que les montages y désignent.
type ALire = (Source, Option<PathBuf>, Vec<Fiche>, Vec<Monte>);

/// Une source relevée, et les repères lus pour elle.
struct Lue {
    source: Id,
    racine: PathBuf,
    releve: Releve,
    reperes: Reperes,
}

fn fiches_de<'a>(atelier: &'a Atelier, source: &Id) -> Vec<&'a Fiche> {
    atelier.fiches.par_id.values().filter(|f| f.source == *source).collect()
}

impl Lue {
    /// Un premier rapprochement, sans suite, pour lire hors du verrou les repères dont le vrai aura besoin.
    fn lire(atelier: &Path, source: &Source, racine: PathBuf, fiches: &[Fiche], montes: &[Monte]) -> Result<(Self, Rapproche), Erreur> {
        let mut releve = relever_source(&racine)?;
        copies::ecarter(&mut releve, atelier, &source.id);
        let mut lue = Self { source: source.id.clone(), releve, reperes: Reperes::new(racine.clone()), racine };
        let a_blanc = lue.rapprocher(source, &fiches.iter().collect::<Vec<_>>(), montes, VIDEOS_MAX);
        lue.reperes.sur_disque = false;
        Ok((lue, a_blanc))
    }

    fn rapprocher(&mut self, source: &Source, fiches: &[&Fiche], montes: &[Monte], places: usize) -> Rapproche {
        rapprocher(source, fiches, montes, &Terrain::new(&self.racine, &self.releve), &mut self.reperes, places)
    }

    /// Un film en train de se fabriquer, ou une copie en route dont la vidéo d'origine n'a pas encore été reconnue.
    fn s_ecrit(&self, fiche: &Fiche) -> bool {
        let sien = |chemin: &str| self.releve.fichiers.iter().find(|f| f.chemin == chemin);
        fiche.pieces.values().filter_map(|p| sien(&p.chemin)).any(|f| Trace { octets: f.octets, modifie: f.modifie }.fraiche())
    }
}

pub(crate) fn relire(regie: &Regie) -> Result<Bilan, Erreur> {
    tout(regie, false)
}

/// `seule` : personne ne l'a demandée (`relire_seule.rs`).
pub(super) fn tout(regie: &Regie, seule: bool) -> Result<Bilan, Erreur> {
    let donnees = &regie.lieux.donnees;
    let (dossier_de_regie, a_lire): (PathBuf, Vec<ALire>) = {
        let mut etat = regie.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(donnees)?;
        // Un autre ordinateur a pu ajouter ces mêmes vidéos : sans cela elles arriveraient en double.
        atelier.relire()?;
        let a_lire = atelier.fiche.sources.iter().map(|s| (s.clone(), sources.racine(&s.id).ok(), fiches_de(atelier, &s.id).into_iter().cloned().collect(), montages::dans(&atelier.montages, &s.id))).collect();
        // Toujours : un dossier débranché ou un fichier effacé se voit aux écrans sans changer aucune fiche.
        let dossier = atelier.racine.clone();
        etat.annonces.push(Evenement::Atelier);
        (dossier, a_lire)
    };
    let mut absentes = 0;
    let mut refusee = None;
    let (mut lues, mut sans_sons) = (Vec::new(), Vec::new());
    for (source, racine, fiches, montes) in a_lire {
        match racine.map(|r| Lue::lire(&dossier_de_regie, &source, r, &fiches, &montes)) {
            None => {
                absentes += 1;
                sans_sons.push((source.id, Vec::new()));
            }
            Some(Ok((lue, _))) => lues.push(lue),
            // Les autres dossiers se relisent quand même ; celui-ci se dit à la fin.
            Some(Err(e)) => {
                refusee = Some(e);
                sans_sons.push((source.id, Vec::new()));
            }
        }
    }
    sons::noter(&mut *regie.etat()?, donnees, sans_sons)?;
    regie.medias.reprendre();
    let bilan = ranger(regie, &mut lues, seule)?;
    refusee.map_or(Ok(Bilan { sources_absentes: absentes, ..bilan }), Err)
}

pub(crate) fn retrouver(regie: &Regie, source: &Id, lieu: &str) -> Result<Bilan, Erreur> {
    let donnees = &regie.lieux.donnees;
    let (dossier_de_regie, racine, connue, fiches, montes) = {
        let mut etat = regie.etat()?;
        let racine = lieux::verifier(&mut etat, donnees, lieu, Some(source))?;
        let atelier = etat.atelier(donnees)?;
        let connue = atelier.fiche.sources.iter().find(|s| s.id == *source).cloned();
        let connue = connue.ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce dossier de vidéos n'est plus dans la liste.")))?;
        (atelier.racine.clone(), racine, connue, fiches_de(atelier, source).into_iter().cloned().collect::<Vec<_>>(), montages::dans(&atelier.montages, source))
    };
    let (lue, a_blanc) = Lue::lire(&dossier_de_regie, &connue, racine, &fiches, &montes)?;
    if a_blanc.presents == 0 && a_blanc.introuvables > 0 {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Aucune des vidéos suivies n'est dans ce dossier. Choisis celui où elles sont maintenant.")));
    }
    lieux::noter(&mut *regie.etat()?, donnees, source, &lue.racine)?;
    let bilan = ranger(regie, &mut [lue], false)?;
    regie.etat()?.annonces.push(Evenement::Atelier);
    Ok(bilan)
}

fn ranger(regie: &Regie, lues: &mut [Lue], seule: bool) -> Result<Bilan, Erreur> {
    let mut essai = 1;
    loop {
        match ranger_une_fois(regie, lues, seule, essai > 1) {
            Err(e) if e.code == CodeErreur::ChangeAilleurs && essai < ESSAIS => essai += 1,
            fini => return fini,
        }
    }
}

fn ranger_une_fois(regie: &Regie, lues: &mut [Lue], seule: bool, relire_avant: bool) -> Result<Bilan, Erreur> {
    let donnees = &regie.lieux.donnees;
    let mut etat = regie.etat()?;
    let sources = etat.sources();
    let atelier = etat.atelier(donnees)?;
    if relire_avant {
        atelier.relire()?;
    }
    let mut bilan = RIEN;
    let (mut visibles, mut discrets, mut lus) = (Vec::new(), Vec::new(), Vec::new());
    let mut montes = Vec::new();
    let mut places = VIDEOS_MAX.saturating_sub(atelier.fiches.par_id.len());
    for lue in lues {
        // Retirée ou déplacée pendant le relevé : ce qu'on y a vu ne vaut plus.
        let source = atelier.fiche.sources.iter().find(|s| s.id == lue.source).filter(|s| sources.racine(&s.id).is_ok_and(|r| r == lue.racine));
        let Some(source) = source else { continue };
        let mut trouve = lue.rapprocher(source, &fiches_de(atelier, &lue.source), &montages::dans(&atelier.montages, &lue.source), places);
        montes.append(&mut trouve.montes);
        if seule {
            trouve.nouvelles.retain(|fiche| !lue.s_ecrit(fiche));
        }
        places -= trouve.nouvelles.len();
        bilan.ajoutees += trouve.nouvelles.len() as u32;
        bilan.retrouvees += trouve.retrouvees;
        bilan.introuvables += trouve.introuvables;
        visibles.extend(trouve.nouvelles.into_iter().chain(trouve.changees));
        discrets.extend(trouve.reperes_seuls);
        lus.push((lue.source.clone(), if trouve.podcast { Vec::new() } else { sons::du_releve(&lue.releve) }));
    }
    sons::noter(&mut etat, donnees, lus)?;
    let atelier = etat.atelier(donnees)?;
    let montees = montages::noter(atelier, montes)?;
    let en_changements = |fiches: Vec<Fiche>| fiches.into_iter().map(|f| Changement::Fiche(f.id.clone(), Some(Box::new(f))));
    let discrets: Vec<Changement> = en_changements(discrets).collect();
    // Annulée, une vidéo que personne n'a demandée reviendrait à la relecture suivante : elle se retire, elle ne s'annule pas.
    let dire_les_montages = (!montees.is_empty()).then_some(Evenement::Videos { videos: Some(montees) });
    if visibles.is_empty() || seule {
        let a_dire = !visibles.is_empty();
        let changees: Vec<Changement> = en_changements(visibles).chain(discrets).collect();
        if !changees.is_empty() {
            noter_reperes(atelier, changees)?;
        }
        // L'annonce du début a pu partir avec une autre demande, avant ce changement.
        if a_dire {
            etat.annonces.push(Evenement::Atelier);
        }
        etat.annonces.extend(dire_les_montages);
        return Ok(bilan);
    }
    let quoi = match bilan.ajoutees {
        0 => dit!("Fichiers retrouvés").into(),
        1 => dit!("Nouvelle vidéo trouvée").into(),
        n => dit!("{n} nouvelles vidéos trouvées"),
    };
    inscrire(atelier, Entree::nouvelle(quoi, None, Vec::new()), en_changements(visibles).chain(discrets).collect())?;
    etat.annonces.push(Evenement::Atelier);
    etat.annonces.extend(dire_les_montages);
    Ok(bilan)
}
