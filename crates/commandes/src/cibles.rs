//! La seule façon de passer d'une `Cible` à un fichier : rien ne sort de ce que l'utilisateur a ouvert à Régie.
use regie_langues::dit;
use crate::chemins::resoudre;
use crate::erreurs::{fichier_introuvable, refus};
use crate::reconnaitre::genre;
use crate::sources::{dans_le_nuage, Trace};
use crate::{bibliotheque, journal, Regie};
use regie_formats::{Cible, CodeErreur, Erreur, Genre};
use std::path::PathBuf;

/// Un fichier choisi, prêt à être lu.
pub(crate) struct Choisi {
    /// Réel : liens résolus.
    pub chemin: PathBuf,
    pub trace: Trace,
    pub nom: String,
    pub genre: Genre,
}

pub(crate) fn chemin(regie: &Regie, cible: &Cible) -> Result<PathBuf, Erreur> {
    match cible {
        Cible::Video { video, chemin } => regie.fichier(video, chemin),
        Cible::Element { element } => bibliotheque::montrable(regie, element, None),
        Cible::Preuve { element, preuve } => bibliotheque::montrable(regie, element, Some(preuve)),
        Cible::Lieu { lieu } => regie.etat()?.autorisations.exiger(lieu),
        Cible::Source { source, chemin } => {
            let racine = regie.etat()?.sources().racine(source)?;
            resoudre(&racine, chemin)
        }
        Cible::Ouvrage { travail } => regie.outils.ouvrage(travail).filter(|c| c.is_file()).ok_or_else(fichier_introuvable),
        Cible::Journal {} => Some(regie.lieux.donnees.join(journal::NOM)).filter(|c| c.is_file()).ok_or_else(fichier_introuvable),
    }
}

pub(crate) fn ouvrir(regie: &Regie, cible: &Cible) -> Result<Choisi, Erreur> {
    let chemin = dunce::canonicalize(chemin(regie, cible)?).map_err(|_| fichier_introuvable())?;
    let infos = chemin.metadata().map_err(|_| fichier_introuvable())?;
    if infos.is_dir() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("C'est un dossier. Dépose les fichiers qu'il contient.")));
    }
    if !infos.is_file() {
        return Err(fichier_introuvable());
    }
    if dans_le_nuage(&infos) {
        return Err(refus(CodeErreur::FichierIllisible, dit!("Ce fichier est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence.")));
    }
    let nom = chemin.file_name().unwrap_or_default().to_string_lossy().into_owned();
    Ok(Choisi { genre: genre(&chemin), trace: Trace::new(&infos), nom, chemin })
}
