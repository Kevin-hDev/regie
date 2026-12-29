//! `montages/<vidéo>.json` : ce qu'on en lit, et ce qu'on a le droit d'y mettre. Il s'écrit par `historique`, comme
//! une fiche ; seul un montage repris d'une sauvegarde passe à côté, parce qu'il n'y a rien à annuler.
use super::changer::ranger;
use crate::chemins::lire_morceau;
use crate::erreurs::{disque, refus, trop_recent};
use crate::reperes::empreinte;
use regie_formats::bornes::MONTAGE_OCTETS;
use regie_formats::{CodeErreur, Erreur, Id, Montage, VERSION_MONTAGE};
use regie_langues::dit;
use serde::Deserialize;
use std::path::Path;

pub(super) const DOSSIER: &str = "montages";

pub(crate) fn chemin(video: &Id) -> String {
    format!("{DOSSIER}/{video}.json")
}

pub(super) enum Lecture {
    Aucun,
    Lu(Box<Montage>),
    Illisible,
    /// Écrit par une Régie plus récente, sous une forme que celle-ci ne connaît pas.
    TropRecent,
}

#[derive(Deserialize)]
struct Numero {
    version: u32,
}

/// `racine` : l'atelier, ou une de ses sauvegardes.
pub(super) fn ouvrir(racine: &Path, video: &Id) -> Result<Lecture, Erreur> {
    let octets = match lire_morceau(racine, &chemin(video), MONTAGE_OCTETS) {
        // Trop gros : ce n'est pas Régie qui l'a écrit ainsi.
        Err(erreur) if erreur.code == CodeErreur::FichierIllisible => return Ok(Lecture::Illisible),
        lus => lus?,
    };
    let Some(octets) = octets else { return Ok(Lecture::Aucun) };
    if let Some(mut montage) = serde_json::from_slice::<Montage>(&octets).ok().filter(|m| m.video == *video && m.verifier().is_ok()) {
        // Le fichier a pu être retouché à la main.
        ranger(&mut montage);
        return Ok(Lecture::Lu(Box::new(montage)));
    }
    let recent = serde_json::from_slice::<Numero>(&octets).is_ok_and(|n| n.version > VERSION_MONTAGE);
    Ok(if recent { Lecture::TropRecent } else { Lecture::Illisible })
}

/// `None` : la vidéo n'a pas de montage. Illisible, il se dit : l'écraser perdrait un travail qu'une sauvegarde peut rendre.
pub(crate) fn lire(racine: &Path, video: &Id) -> Result<Option<Montage>, Erreur> {
    match ouvrir(racine, video)? {
        Lecture::Aucun => Ok(None),
        Lecture::Lu(montage) => Ok(Some(*montage)),
        Lecture::Illisible => Err(refus(CodeErreur::FichierIllisible, dit!("Ce montage ne se lit pas."))),
        Lecture::TropRecent => Err(trop_recent()),
    }
}

/// Pour le changer : celui d'une version plus récente ne se touche pas.
pub(crate) fn modifiables(racine: &Path, video: &Id) -> Result<Option<Montage>, Erreur> {
    let montage = lire(racine, video)?;
    if montage.as_ref().is_some_and(|m| m.version > VERSION_MONTAGE) { Err(trop_recent()) } else { Ok(montage) }
}

/// Sur une ligne : mis en page, le fichier pèserait trois fois plus. Refusé d'avance si Régie ne pouvait plus le relire.
pub(crate) fn en_texte(montage: &Montage) -> Result<String, Erreur> {
    montage.verifier()?;
    let texte = serde_json::to_string(montage).map_err(|e| disque(e.into()))?;
    if texte.len() as u64 > MONTAGE_OCTETS {
        return Err(refus(CodeErreur::Plein, dit!("Ce montage est trop chargé pour être gardé. Retire des plans ou des sons, puis recommence.")));
    }
    Ok(texte)
}

/// Sans sa révision ni sa date, qui changent à chaque écriture.
pub(crate) fn trace(montage: &Montage) -> Result<String, Erreur> {
    let sans = Montage { revision: 0, modifie_le: String::new(), ..montage.clone() };
    serde_json::to_vec(&sans).map(|texte| empreinte(&texte)).map_err(|e| disque(e.into()))
}
