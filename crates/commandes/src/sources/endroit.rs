//! Où naît une vidéo quand on désigne un dossier précis : dans quelle source il est, et où dedans. Celui qu'elle ne
//! connaît pas rend une source neuve, à suivre une fois la vidéo posée dedans.
use regie_langues::dit;
use super::creer::par_dossier;
use super::lieux::{neuve, verifier};
use super::releve::{jamais_releve, lignee, relatif};
use crate::atelier::est_un_atelier;
use crate::erreurs::{disque, refus};
use crate::etat::Etat;
use crate::reconnaitre::compose;
use regie_formats::bornes::NOM_CARACTERES;
use regie_formats::{CodeErreur, Erreur, Source};
use std::path::{Path, PathBuf};

/// La vidéo, sa place « 5 Montage » et son film prennent trois niveaux : plus profond, la relecture ne les verrait pas.
const NIVEAUX_D_UNE_VIDEO: usize = 3;

/// La source, son emplacement réel, et le chemin de `lieu` dedans, vide pour elle-même.
pub(super) fn trouver(etat: &mut Etat, donnees: &Path, lieu: &str) -> Result<(Source, PathBuf, String), Erreur> {
    let voulu = dunce::canonicalize(etat.autorisations.exiger(lieu)?).map_err(disque)?;
    let emplacements = etat.sources();
    let atelier = etat.atelier(donnees)?;
    // La plus proche : une source peut être dans l'atelier, lui-même posé dans une autre source.
    let sources = atelier.fiche.sources.iter().filter_map(|s| Some((s, emplacements.racine(&s.id).ok()?)));
    let proche = sources.filter(|(_, racine)| voulu.starts_with(racine)).max_by_key(|(_, racine)| racine.as_os_str().len());
    let Some((source, racine)) = proche else {
        let racine = verifier(etat, donnees, lieu, None)?;
        let nom = racine.file_name().map_or_else(|| lieu.into(), |n| n.to_string_lossy());
        return Ok((neuve(nom.chars().take(NOM_CARACTERES).collect()), racine, String::new()));
    };
    par_dossier(source)?;
    let dans = relatif(&racine, &voulu).filter(|_| voulu.is_dir()).ok_or_else(sans_suivi)?;
    let etages = lignee(&dans).count();
    let saute = dans.split('/').any(|nom| nom.starts_with('.') || jamais_releve(nom)) && !dans.is_empty();
    if saute || etages + NIVEAUX_D_UNE_VIDEO > super::NIVEAUX_MAX || voulu.ancestors().take(etages).any(est_un_atelier) {
        return Err(sans_suivi());
    }
    let prise = atelier.fiches.par_id.values().filter(|f| f.source == source.id).find(|f| lignee(&dans).any(|d| compose(d) == compose(&f.dossier)));
    if let Some(fiche) = prise {
        return Err(refus(CodeErreur::DemandeInvalide, &dit!("Ce dossier est celui de la vidéo « {} ». Choisis celui qui la contient.", fiche.titre)));
    }
    Ok((source.clone(), racine, dans))
}

fn sans_suivi() -> Erreur {
    refus(CodeErreur::DemandeInvalide, dit!("Régie ne lit pas ce dossier : une vidéo créée là n'y serait pas suivie. Choisis-en un autre."))
}
