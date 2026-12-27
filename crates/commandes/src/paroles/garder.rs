//! `paroles/<vidéo>.json` : ce qu'on en lit, et ce qu'on a le droit d'y mettre. Il s'écrit par `historique`, comme une fiche.
use regie_langues::dit;
use super::instants::ranger;
use crate::chemins::lire_morceau;
use crate::erreurs::{disque, refus, trop_recent};
use crate::reperes::empreinte;
use regie_formats::bornes::PAROLES_OCTETS;
use regie_formats::{CodeErreur, Erreur, Id, Paroles, Phrase, VERSION_PAROLES};
use serde::Deserialize;
use std::ops::Range;
use std::path::Path;

/// Ce qu'une action change aux paroles d'une vidéo.
pub(crate) enum Geste {
    /// Une écoute. `None` : comme si on ne l'avait jamais écoutée.
    Tout(Option<Box<Paroles>>),
    /// `avant` absente : elle revient. `apres` absente : elle s'en va. `rang` : sa place, entre celles du même instant.
    /// `ecoutee_le` : son écoute, la seule où elle a sa place.
    Phrase { ecoutee_le: String, rang: usize, avant: Option<Phrase>, apres: Option<Phrase> },
}

pub(crate) fn chemin(video: &Id) -> String {
    format!("paroles/{video}.json")
}

pub(crate) fn phrase_changee() -> Erreur {
    refus(CodeErreur::ChangeAilleurs, dit!("Cette phrase a changé entre-temps. Relis-la, puis recommence."))
}

#[derive(Deserialize)]
struct Numero {
    version: u32,
}

/// `None` : jamais écoutée. Illisible, elle se dit : l'écraser perdrait des corrections qu'une copie de sauvegarde peut rendre.
pub(crate) fn lire(atelier: &Path, video: &Id) -> Result<Option<Paroles>, Erreur> {
    let Some(octets) = lire_morceau(atelier, &chemin(video), PAROLES_OCTETS)? else { return Ok(None) };
    let lues = serde_json::from_slice::<Paroles>(&octets).ok().filter(|p| p.video == *video && p.verifier().is_ok());
    let Some(paroles) = lues else {
        let recente = serde_json::from_slice::<Numero>(&octets).is_ok_and(|n| n.version > VERSION_PAROLES);
        return Err(if recente { trop_recent() } else { refus(CodeErreur::FichierIllisible, dit!("Les paroles de cette vidéo sont illisibles. Récupère une copie de sauvegarde du dossier de Régie, puis recommence.")) });
    };
    // Le fichier a pu être retouché à la main.
    Ok(Some(en_ordre(paroles)))
}

/// Passé ici, le temps avance toujours, d'une phrase à l'autre et d'un mot à l'autre.
pub(crate) fn en_ordre(mut paroles: Paroles) -> Paroles {
    paroles.phrases.iter_mut().for_each(ranger);
    paroles.phrases.sort_by(|a, b| a.debut_s.total_cmp(&b.debut_s));
    paroles
}

/// Pour les changer : celles d'une version plus récente ne se touchent pas.
pub(crate) fn modifiables(atelier: &Path, video: &Id) -> Result<Option<Paroles>, Erreur> {
    let paroles = lire(atelier, video)?;
    if paroles.as_ref().is_some_and(|p| p.version > VERSION_PAROLES) { Err(trop_recent()) } else { Ok(paroles) }
}

/// Sur une ligne : mis en page, le fichier pèserait trois fois plus. Refusé d'avance si Régie ne pouvait plus le relire.
pub(crate) fn en_texte(paroles: &Paroles) -> Result<String, Erreur> {
    paroles.verifier()?;
    let texte = serde_json::to_string(paroles).map_err(|e| disque(e.into()))?;
    if texte.len() as u64 > PAROLES_OCTETS {
        return Err(refus(CodeErreur::Plein, dit!("Il y a trop de paroles dans cette vidéo pour les garder.")));
    }
    Ok(texte)
}

/// Sans sa révision, qui change à chaque écriture.
pub(crate) fn trace(paroles: &Paroles) -> Result<String, Erreur> {
    serde_json::to_vec(&Paroles { revision: 0, ..paroles.clone() }).map(|t| empreinte(&t)).map_err(|e| disque(e.into()))
}

/// Où mettre `voulue` à la place d'`actuelle`. `None` : la vidéo a été réécoutée, `actuelle` n'est plus là telle quelle, ou `voulue` y est déjà.
pub(crate) fn place(paroles: &Paroles, ecoutee_le: &str, rang: usize, actuelle: Option<&Phrase>, voulue: Option<&Phrase>) -> Option<Range<usize>> {
    // Absente, rien d'autre ne dit que la phrase vient d'une autre écoute : elle s'ajouterait à celle qui l'a entendue de nouveau.
    if paroles.ecoutees_le != ecoutee_le {
        return None;
    }
    let phrases = &paroles.phrases;
    if let Some(actuelle) = actuelle {
        return phrases.iter().position(|p| p == actuelle).map(|la| la..la + 1);
    }
    let voulue = voulue?;
    // D'autres ont pu s'en aller depuis : c'est l'instant qui dit la place.
    let (de, a) = (phrases.partition_point(|p| p.debut_s < voulue.debut_s), phrases.partition_point(|p| p.debut_s <= voulue.debut_s));
    let ici = rang.clamp(de, a);
    (!phrases.iter().any(|p| p.id == voulue.id)).then_some(ici..ici)
}
