//! Le contrôle d'une vidéo en cours, pour les écrans. Une liste ne lance rien ; ouvrir une vidéo la fait mesurer.
use regie_langues::dit;
use super::analyses::Sort;
use super::faits::{Faits, Regles, Vu};
use super::fichier::{absent, trouver};
use super::{controler, mesure};
use crate::cache::Cache;
use crate::erreurs::refus;
use crate::etat::{self, Etat};
use crate::fabriques::fraicheur::Lecture;
use crate::medias::{Demande, Medias};
use crate::pose;
use crate::reperes::repere;
use crate::Regie;
use regie_formats::{CodeErreur, Controle, Erreur, Etape, EtatAnalyse, EtatFichier, EtatPose, Fiche, Id, ImagePlanche};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Une vidéo et ce qui sert à la contrôler, déjà copiés.
#[derive(Clone, Copy)]
pub(crate) struct Examen<'a> {
    pub regles: &'a Regles,
    pub fiche: &'a Fiche,
    /// Le dossier de sa source, résolu, ou rien si elle est débranchée.
    pub racine: Option<&'a Path>,
    pub pose: EtatPose,
}

/// Le même, relu pour une action ou à la fin d'une mesure.
pub(super) struct Releve {
    regles: Regles,
    fiche: Fiche,
    racine: Option<PathBuf>,
    pose: EtatPose,
}

impl Releve {
    pub(super) fn lire(etat: &Mutex<Etat>, donnees: &Path, cache: &Cache, video: &Id) -> Result<Self, Erreur> {
        let (fiche, montees, regles, sources) = {
            let mut etat = etat::ouvrir(etat)?;
            let sources = etat.sources();
            let atelier = etat.atelier(donnees)?;
            let fiche = atelier.video(video)?;
            (fiche.clone(), pose::fiche::traces(atelier.montages.get_key_value(video)), Regles::de(atelier, [fiche]), sources)
        };
        let racine = sources.racine(&fiche.source).ok();
        let pose = pose::fiche::etat(&fiche, montees.get(video).map(String::as_str), racine.as_deref(), cache, Lecture::Entiere);
        Ok(Self { regles, fiche, racine, pose })
    }

    pub(super) fn examen(&self) -> Examen<'_> {
        Examen { regles: &self.regles, fiche: &self.fiche, racine: self.racine.as_deref(), pose: self.pose }
    }

    /// Ce qui est à trier, publié ou abandonné ne se contrôle pas.
    pub(super) fn en_cours(regie: &Regie, video: &Id) -> Result<Self, Erreur> {
        let releve = Self::lire(&regie.etat, &regie.lieux.donnees, &regie.medias.cache, video)?;
        if en_cours(&releve.fiche) { Ok(releve) } else { Err(refus(CodeErreur::DemandeInvalide, dit!("Seule une vidéo en cours se contrôle. Donne-lui une étape d'abord."))) }
    }
}

fn en_cours(fiche: &Fiche) -> bool {
    matches!(fiche.etape, Etape::EnCours { .. })
}

/// Pour une liste : avec ce qui est déjà mesuré, sans relire aucun fichier. Jamais mesurée, une vidéo n'est pas prête.
pub(crate) fn pret(regie: &Regie, examen: Examen<'_>) -> bool {
    let Ok((chemin, trace)) = trouver(examen) else { return false };
    let Some(Sort::Faite(faite)) = regie.analyses.sort(&regie.medias, &Medias::cle_d_analyse(&chemin, trace), None) else { return false };
    controler(&Faits::lire(examen, Vu::mesure(faite))).restent == 0
}

pub(crate) fn ouvrir(regie: &Regie, examen: Examen<'_>) -> Option<Controle> {
    en_cours(examen.fiche).then(|| {
        let faits = Faits::lire(examen, regarder(regie, examen, true));
        mesure::retrouver(regie, examen, &faits);
        controler(&faits)
    })
}

/// `mesurer` : lancer la mesure si ce fichier n'en a jamais eu.
pub(super) fn regarder(regie: &Regie, examen: Examen<'_>, mesurer: bool) -> Vu {
    let (chemin, trace) = match trouver(examen) {
        Ok(la) => la,
        Err(etat) => return Vu::sans(etat),
    };
    let demande = Demande { chemin: chemin.clone(), trace, video: Some(examen.fiche.id.clone()), affiche: false };
    let connu = regie.medias.connaitre(vec![demande]).pop().unwrap_or_default();
    if connu.en_ecriture {
        return Vu::sans(EtatFichier::EnEcriture);
    }
    // Une décision se prend aussi avant la fin de la mesure : elle porte sur ce fichier-là.
    let repere = repere(&chemin).ok();
    let analyse = match regie.analyses.sort(&regie.medias, &Medias::cle_d_analyse(&chemin, trace), repere.as_ref()) {
        Some(Sort::Faite(faite)) => return Vu::mesure(faite),
        Some(Sort::EnCours) => EtatAnalyse::EnCours,
        Some(Sort::Ratee) => EtatAnalyse::Ratee,
        None if mesurer => match mesure::lancer(regie, examen, chemin, trace) {
            Ok(_) => EtatAnalyse::EnCours,
            Err(e) if e.code == CodeErreur::ProgrammeAbsent => EtatAnalyse::Ratee,
            // Trop de travaux à la fois, ou Régie se ferme : l'utilisateur la relancera.
            Err(_) => EtatAnalyse::AFaire,
        },
        Some(Sort::Arretee) | None => EtatAnalyse::AFaire,
    };
    Vu { fichier: EtatFichier::Present, analyse, mesures: connu.mesures, faite: None, repere }
}

pub(crate) fn planche(regie: &Regie, video: &Id) -> Result<Vec<ImagePlanche>, Erreur> {
    let releve = Releve::lire(&regie.etat, &regie.lieux.donnees, &regie.medias.cache, video)?;
    let (chemin, trace) = trouver(releve.examen()).map_err(absent)?;
    regie.medias.planche(&chemin, trace)
}
