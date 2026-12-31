//! Une action se bascule si rien de ce qu'elle touche n'a changé depuis. L'entrée peut être forgée par quelqu'un d'autre :
//! elle ne fait effacer ou écraser que ce que Régie a écrit.
use super::dehors::etat;
use super::{trace_atelier, Defaire, Entree};
use crate::atelier::{lire_fiche_atelier, Atelier};
use crate::chemins::{poids, resoudre};
use crate::couvertures;
use crate::etat::Sources;
use crate::fiches::{self, Rangee};
use crate::montages;
use crate::paroles::{self, place, trace};
use crate::reperes::empreinte;
use crate::textes::{self, est_texte, versions};
use regie_formats::bornes::{ELEMENTS_OCTETS, FICHES_OCTETS, IDEES_OCTETS, TEXTE_OCTETS};
use regie_formats::{Automation, Element, Fiche, FicheAtelier, Id, Idee, Montage, Paroles, Question, VERSION_ATELIER, VERSION_MONTAGE, VERSION_PAROLES};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Ce que les actions déjà regardées ont fait relire : cent actions sur les mêmes trois cents vidéos ne les lisent qu'une fois.
pub(super) struct Relu {
    /// Ce qu'on peut encore relire. Au-delà, une action plus ancienne attend que celles d'après soient annulées.
    pub reste: u64,
    /// Par chemin dans l'atelier, montages compris. `None` : illisible, donc jamais annulable.
    fiches: BTreeMap<String, Option<Option<String>>>,
    atelier: Option<Option<String>>,
    /// Par vidéo : ses corrections, l'une après l'autre, regardent le même fichier.
    paroles: BTreeMap<Id, Option<Option<Paroles>>>,
}

impl Relu {
    /// Toutes les fiches, toute la bibliothèque et toutes les idées y tiennent : une seule action a pu les changer toutes.
    pub(super) fn rien() -> Self {
        Self { reste: FICHES_OCTETS + ELEMENTS_OCTETS + IDEES_OCTETS, fiches: BTreeMap::new(), atelier: None, paroles: BTreeMap::new() }
    }

    fn intacte<T: Rangee>(&mut self, atelier: &Path, id: &Id, avant: Option<&T>, apres: &Option<String>) -> bool {
        let Self { reste, fiches, .. } = self;
        let relire = || fiches::lire_encore::<T>(atelier, id, reste).ok()?.as_ref().map(fiches::trace).transpose().ok();
        let a_sa_place = avant.is_none_or(|avant| avant.id() == id && avant.version() <= T::VERSION && avant.verifier().is_ok());
        a_sa_place && fiches.entry(fiches::chemin_de::<T>(id)).or_insert_with(relire).as_ref() == Some(apres)
    }

    fn atelier(&mut self, atelier: &Atelier) -> Option<&String> {
        let relire = || lire_fiche_atelier(&atelier.racine).and_then(|f| trace_atelier(&f)).ok();
        self.atelier.get_or_insert_with(relire).as_ref()
    }

    /// `None` : illisibles, d'une version plus récente, ou d'une vidéo qui n'est plus là. On n'y touche pas.
    fn paroles(&mut self, atelier: &Atelier, video: &Id) -> Option<Option<&Paroles>> {
        let Self { reste, paroles, .. } = self;
        let relire = || {
            atelier.video(video).ok()?;
            *reste = reste.checked_sub(poids(&atelier.racine, &paroles::chemin(video)).unwrap_or(0))?;
            paroles::modifiables(&atelier.racine, video).ok()
        };
        paroles.entry(video.clone()).or_insert_with(relire).as_ref().map(Option::as_ref)
    }

    /// La vidéo n'a pas à être là : une création rétablie rend la fiche et le montage ensemble.
    fn montage(&mut self, atelier: &Path, video: &Id, avant: Option<&Montage>, apres: &Option<String>) -> bool {
        let Self { reste, fiches, .. } = self;
        let chemin = montages::chemin(video);
        let relire = || {
            *reste = reste.checked_sub(poids(atelier, &chemin).unwrap_or(0))?;
            montages::modifiables(atelier, video).ok()?.as_ref().map(montages::trace).transpose().ok()
        };
        let a_sa_place = avant.is_none_or(|m| m.video == *video && m.version <= VERSION_MONTAGE && m.verifier().is_ok());
        a_sa_place && fiches.entry(chemin.clone()).or_insert_with(relire).as_ref() == Some(apres)
    }
}

/// Le texte de l'utilisateur visé et son contenu, s'il est toujours dans l'un des états que l'action a pu laisser.
pub(super) fn intact(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str, etats: &[String], relu: &mut Relu) -> Option<(PathBuf, Vec<u8>)> {
    let (fichier, octets) = if relu.reste > 0 { textes::ouvrir(atelier, sources, video, relatif).ok()? } else { return None };
    relu.reste = relu.reste.saturating_sub(octets.len() as u64);
    etats.contains(&empreinte(&octets)).then_some((fichier, octets))
}

/// Un texte créé par Régie naît vide. Quoi que dise l'entrée, on n'efface qu'un texte vide.
pub(super) fn encore_vide(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str, relu: &mut Relu) -> Option<PathBuf> {
    intact(atelier, sources, video, relatif, &[empreinte(b"")], relu).map(|(fichier, _)| fichier)
}

/// Où remettre un fichier effacé, si rien n'a pris sa place. Son dossier, lui, doit exister, et dans la source.
pub(crate) fn place_libre(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str) -> Option<PathBuf> {
    let racine = sources.racine(&atelier.video(video).ok()?.source).ok()?;
    let (dossier, nom) = match relatif.rsplit_once('/') {
        Some((dossier, nom)) => (resoudre(&racine, dossier).ok()?, nom),
        None => (dunce::canonicalize(racine).ok()?, relatif),
    };
    // Un nom, et un seul : ni `..`, ni un étage caché derrière une barre de Windows.
    let simple = Path::new(nom).file_name().is_some_and(|n| n == nom) && !nom.contains('\\');
    let cible = dossier.join(nom);
    (simple && dossier.is_dir() && matches!(etat(&cible), Ok(None))).then_some(cible)
}

/// Rendue, une fiche d'une version plus récente, d'un autre dossier ou hors des limites fermerait celui-ci à Régie.
pub(super) fn a_cet_atelier(atelier: &Atelier, avant: &FicheAtelier) -> bool {
    avant.version <= VERSION_ATELIER && avant.id == atelier.fiche.id && avant.verifier().is_ok()
}

/// Une source qui repartirait avec l'action laisserait sans dossier les vidéos qu'une action suivante y a mises : c'est elle qu'il faut annuler d'abord.
fn sans_orpheline(atelier: &Atelier, avant: &FicheAtelier, entree: &Entree) -> bool {
    let partantes: BTreeSet<&Id> = atelier.fiche.sources.iter().map(|s| &s.id).filter(|id| avant.sources.iter().all(|s| s.id != **id)).collect();
    let emportees: BTreeSet<&Id> = entree.defaire.iter().filter_map(|d| if let Defaire::Fiche { id, avant: None, .. } = d { Some(id) } else { None }).collect();
    partantes.is_empty() || atelier.fiches.par_id.values().all(|f| !partantes.contains(&f.source) || emportees.contains(&f.id))
}

/// Une vidéo ne revient qu'avec sa source : là, ou rendue par la même action.
fn a_sa_source(atelier: &Atelier, entree: &Entree, fiche: &Fiche) -> bool {
    atelier.fiche.sources.iter().any(|s| s.id == fiche.source) || entree.defaire.iter().any(|d| matches!(d, Defaire::Atelier { .. }))
}

pub(super) fn annulable(atelier: &Atelier, sources: &Sources, entree: &Entree, relu: &mut Relu) -> bool {
    // Hors des fiches, chaque morceau relit un fichier entier. Une action de Régie n'en a qu'un ; une entrée forgée, sans fin.
    let un_au_plus = entree.defaire.iter().filter(|d| !matches!(d, Defaire::Fiche { .. } | Defaire::Element { .. } | Defaire::Idee { .. } | Defaire::Question { .. } | Defaire::Automation { .. })).nth(1).is_none();
    un_au_plus && entree.defaire.iter().all(|d| match d {
        Defaire::Fiche { id, avant, apres } => avant.as_ref().is_none_or(|f| a_sa_source(atelier, entree, f)) && relu.intacte::<Fiche>(&atelier.racine, id, avant.as_deref(), apres),
        Defaire::Element { id, avant, apres } => relu.intacte::<Element>(&atelier.racine, id, avant.as_deref(), apres),
        Defaire::Idee { id, avant, apres } => relu.intacte::<Idee>(&atelier.racine, id, avant.as_deref(), apres),
        Defaire::Question { id, avant, apres } => relu.intacte::<Question>(&atelier.racine, id, avant.as_deref(), apres),
        Defaire::Automation { id, avant, apres } => relu.intacte::<Automation>(&atelier.racine, id, avant.as_deref(), apres),
        Defaire::Atelier { apres, avant } => a_cet_atelier(atelier, avant) && relu.atelier(atelier) == Some(apres) && sans_orpheline(atelier, avant, entree),
        Defaire::Texte { video, chemin, version, apres, avant } => {
            let version = versions::fichier(video, chemin, version);
            poids(&atelier.racine, &version).is_some_and(|octets| octets <= TEXTE_OCTETS as u64) && intact(atelier, sources, video, chemin, &[&avant[..], std::slice::from_ref(apres)].concat(), relu).is_some()
        }
        Defaire::Cree { video, chemin, .. } => encore_vide(atelier, sources, video, chemin, relu).is_some(),
        Defaire::Efface { video, chemin } => est_texte(Path::new(chemin)) && place_libre(atelier, sources, video, chemin).is_some(),
        Defaire::Couverture { video, chemin, avant, apres, .. } => relu.reste > 0 && couvertures::remplacable(atelier, sources, video, chemin, [avant.as_ref(), apres.as_ref()], &mut relu.reste).is_some(),
        Defaire::Paroles { video, avant, apres } => {
            let a_leur_place = avant.as_ref().is_none_or(|p| p.video == *video && p.version <= VERSION_PAROLES && p.verifier().is_ok());
            a_leur_place && relu.paroles(atelier, video).is_some_and(|p| p.map(trace).transpose().is_ok_and(|t| t == *apres))
        }
        Defaire::Phrase { video, ecoutee_le, rang, avant, apres } => relu.paroles(atelier, video).flatten().is_some_and(|p| place(p, ecoutee_le, *rang, apres.as_ref(), avant.as_ref()).is_some()),
        Defaire::Montage { video, avant, apres } => relu.montage(&atelier.racine, video, avant.as_deref(), apres),
    })
}
