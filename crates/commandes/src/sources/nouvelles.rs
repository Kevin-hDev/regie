//! Où naît une vidéo quand personne ne désigne de dossier : celui que l'utilisateur a choisi, sinon celui de Régie dans le projet.
use super::creer::par_dossier;
use super::endroit;
use crate::atelier::{est_le_rangeur, Atelier, MES_VIDEOS, NOUVELLES};
use crate::erreurs::{disque, refus};
use crate::etat::Etat;
use crate::exemple::y_est;
use crate::reconnaitre::compose;
use crate::reglages::ecrire_reglages;
use regie_formats::bornes::SOURCES_MAX;
use regie_formats::{CodeErreur, Erreur, Fait, Id, OuNaissent, Source};
use regie_langues::dit;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Les choix des dossiers retirés restent notés pour l'annulation, jusqu'à ce nombre.
const CHOIX_MAX: usize = 10 * SOURCES_MAX;

/// Ce dossier est « Mes vidéos » ou dedans : ce qui y naît y reste.
pub(crate) fn chez_regie(atelier: &Atelier, racine: &Path) -> bool {
    dunce::canonicalize(atelier.lieu().join(MES_VIDEOS)).is_ok_and(|siennes| racine.starts_with(siennes))
}

/// Le sous-dossier de `racine` où ranger la vidéo, vide pour elle-même. Il n'est pas créé ici.
pub(super) fn rangeur(atelier: &Atelier, source: &Source, racine: &Path) -> Result<String, Erreur> {
    let nom = |lieu: &Path| lieu.file_name().and_then(|n| n.to_str()).is_some_and(est_le_rangeur);
    if chez_regie(atelier, racine) || nom(racine) {
        return Ok(String::new());
    }
    // Le nom tel qu'il est sur le disque : la relecture compare les chemins à la lettre.
    let present = fs::read_dir(racine).map_err(disque)?.filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|n| est_le_rangeur(n)).max_by_key(|n| n == NOUVELLES);
    let Some(present) = present else { return Ok(NOUVELLES.into()) };
    if !racine.join(&present).symlink_metadata().map_err(disque)?.is_dir() {
        return Err(refus(CodeErreur::DemandeInvalide, &dit!("Un fichier, ou un raccourci, s'appelle déjà « {} » dans ce dossier : Régie ne peut pas y ranger la vidéo. Renomme-le, ou choisis un autre dossier dans Réglages, « Mes dossiers ».", present)));
    }
    let prise = atelier.fiches.par_id.values().filter(|f| f.source == source.id).find(|f| compose(&f.dossier) == compose(&present));
    if let Some(fiche) = prise {
        return Err(refus(CodeErreur::DemandeInvalide, &dit!("Ce dossier est celui de la vidéo « {} ». Choisis celui qui la contient.", fiche.titre)));
    }
    Ok(present)
}

/// Le dossier que l'utilisateur a choisi pour les nouvelles vidéos de `source` (rien : celles sans projet), désigné.
pub(super) fn choisi(etat: &mut Etat, donnees: &Path, source: Option<&Id>) -> Result<Option<String>, Erreur> {
    let note = match source {
        // Un dossier retiré garde son choix pour l'annulation : il ne vaut plus tant qu'il n'est pas revenu.
        Some(id) if etat.atelier(donnees)?.fiche.sources.iter().any(|s| &s.id == id) => etat.reglages.dossiers_des_nouvelles.get(id).cloned(),
        Some(_) => None,
        // Dans l'exemple, tout disparaît : rien n'en sort vers un dossier de l'utilisateur.
        None if y_est(etat, donnees) => None,
        None => etat.reglages.nouvelles_sans_projet.clone(),
    };
    let Some(note) = note else { return Ok(None) };
    if !Path::new(&note).is_dir() {
        return Err(refus(CodeErreur::SourceAbsente, dit!("Le dossier choisi pour les nouvelles vidéos n'est plus là. Branche le disque, ou change-le dans Réglages, « Mes dossiers ».")));
    }
    Ok(etat.autorisations.ajouter(&[PathBuf::from(note)])?.pop())
}

/// `lieu` rien : le dossier d'origine. Aucun dossier n'est créé ni suivi ici : la première vidéo s'en charge.
pub(crate) fn choisir(etat: &mut Etat, donnees: &Path, source: Option<Id>, lieu: Option<String>) -> Result<Fait, Erreur> {
    match &source {
        Some(id) => {
            let suivie = etat.atelier(donnees)?.fiche.sources.iter().find(|s| &s.id == id);
            par_dossier(suivie.ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce dossier de vidéos n'est plus dans la liste.")))?)?;
        }
        None if y_est(etat, donnees) => return Err(refus(CodeErreur::DemandeInvalide, dit!("Tu es dans l'exemple, où tout disparaît quand tu le quittes. Quitte-le, puis choisis ton dossier."))),
        None => {}
    }
    let note = lieu.map(|lieu| {
        let (_, racine, dans) = endroit::trouver(etat, donnees, &lieu)?;
        let voulu = if dans.is_empty() { racine } else { racine.join(dans) };
        voulu.into_os_string().into_string().map_err(|_| disque(ErrorKind::InvalidData.into()))
    }).transpose()?;
    let connues: Vec<Id> = etat.atelier(donnees)?.fiche.sources.iter().map(|s| s.id.clone()).collect();
    let mut reglages = etat.reglages.clone();
    match source {
        Some(id) => {
            if reglages.dossiers_des_nouvelles.len() >= CHOIX_MAX {
                reglages.dossiers_des_nouvelles.retain(|id, _| connues.contains(id));
            }
            match note {
                Some(note) => reglages.dossiers_des_nouvelles.insert(id, note),
                None => reglages.dossiers_des_nouvelles.remove(&id),
            };
        }
        None => reglages.nouvelles_sans_projet = note,
    }
    ecrire_reglages(donnees, &reglages)?;
    etat.reglages = reglages;
    Ok(Fait { action: None })
}

/// Ce que les réglages montrent : le chemin court dans le projet, sinon le chemin entier.
pub(crate) fn montre(choix: Option<&String>, racine: &str) -> OuNaissent {
    let Some(choix) = choix else { return OuNaissent { montre: NOUVELLES.into(), choisi: false } };
    let court = Path::new(choix).strip_prefix(racine).ok().and_then(Path::to_str).filter(|c| !c.is_empty());
    OuNaissent { montre: court.unwrap_or(choix).into(), choisi: true }
}

pub(crate) fn sans_projet(choix: Option<String>) -> OuNaissent {
    OuNaissent { choisi: choix.is_some(), montre: choix.unwrap_or_else(|| MES_VIDEOS.into()) }
}
