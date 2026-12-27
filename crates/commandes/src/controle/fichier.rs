//! Quel fichier se contrôle : celui qui partira.
use regie_langues::dit;
use super::Examen;
use crate::chemins::resoudre_dans;
use crate::erreurs::{fichier_introuvable, refus};
use crate::pose::fiche::depart;
use crate::sources::{dans_le_nuage, Trace};
use regie_formats::{ChoixMusique, CodeErreur, Erreur, EtatFichier, EtatPose, Fiche, Role};
use std::path::{Path, PathBuf};

/// Musique posée ici mais pas à jour : la vidéo de départ, dont seul le son va changer.
fn choisi(fiche: &Fiche, pose: EtatPose) -> Option<&str> {
    match (fiche.musique.choix, pose) {
        (ChoixMusique::Ici, EtatPose::AJour) => fiche.fabriques.get(&Role::Finale).map(|f| f.chemin.as_str()),
        (ChoixMusique::Ici, _) => depart(fiche),
        _ => [Role::Finale, Role::Regarder].iter().find_map(|role| fiche.pieces.get(role)).map(|piece| piece.chemin.as_str()),
    }
}

pub(super) fn trouver(examen: Examen<'_>) -> Result<(PathBuf, Trace), EtatFichier> {
    ouvrir(examen.racine, choisi(examen.fiche, examen.pose))
}

/// `racine` : le dossier de la source, résolu, ou rien si elle est débranchée.
pub(crate) fn ouvrir(racine: Option<&Path>, relatif: Option<&str>) -> Result<(PathBuf, Trace), EtatFichier> {
    let relatif = relatif.ok_or(EtatFichier::Aucun)?;
    let chemin = resoudre_dans(racine.ok_or(EtatFichier::SourceAbsente)?, relatif).map_err(|_| EtatFichier::Introuvable)?;
    match chemin.metadata().ok().filter(|m| m.is_file()) {
        None => Err(EtatFichier::Introuvable),
        Some(infos) if dans_le_nuage(&infos) => Err(EtatFichier::DansLeNuage),
        Some(infos) => Ok((chemin, Trace::new(&infos))),
    }
}

/// Pour une action qui a besoin de lui tout de suite.
pub(crate) fn absent(etat: EtatFichier) -> Erreur {
    match etat {
        EtatFichier::Aucun => refus(CodeErreur::Introuvable, dit!("Cette vidéo n'a pas encore de fichier. Ajoute-le, puis recommence.")),
        EtatFichier::SourceAbsente => refus(CodeErreur::SourceAbsente, dit!("Le dossier de cette vidéo n'est pas là. Branche le disque, ou désigne à nouveau le dossier.")),
        EtatFichier::DansLeNuage => refus(CodeErreur::FichierIllisible, dit!("Ce fichier est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence.")),
        EtatFichier::Present | EtatFichier::Introuvable | EtatFichier::EnEcriture => fichier_introuvable(),
    }
}
