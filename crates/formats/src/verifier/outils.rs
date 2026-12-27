use regie_langues::dit;
use super::{chemin, finition::entre, refus};
use crate::{bornes::*, Allegement, Cadrage, Cible, Erreur, Outil};
use std::collections::HashSet;

pub(super) fn cible(cible: &Cible) -> Result<(), Erreur> {
    match cible {
        Cible::Video { chemin: c, .. } | Cible::Source { chemin: c, .. } | Cible::Lieu { lieu: c } => chemin(c),
        Cible::Element { .. } | Cible::Preuve { .. } | Cible::Ouvrage { .. } => Ok(()),
        // Les outils, l'envoi et le ménage traitent des vidéos et des sons.
        Cible::Journal {} => Err(refus(dit!("Le journal se montre seulement dans son dossier."))),
    }
}

/// Un même fichier donné deux fois serait fait deux fois.
fn cibles(cibles: &[Cible], max: usize) -> Result<(), Erreur> {
    if cibles.is_empty() || cibles.len() > max {
        return Err(refus(&dit!("Choisis entre 1 et {max} fichiers à la fois.")));
    }
    if cibles.iter().collect::<HashSet<_>>().len() != cibles.len() {
        return Err(refus(dit!("Le même fichier y est deux fois.")));
    }
    cibles.iter().try_for_each(cible)
}

pub(super) fn transformer(fichiers: &[Cible], outil: &Outil) -> Result<(), Erreur> {
    cibles(fichiers, OUTILS_FICHIERS)?;
    match outil {
        Outil::Alleger { comment: Allegement::Taille { octets } } if !(TAILLE_MIN_OCTETS..=TAILLE_MAX_OCTETS).contains(octets) => Err(refus(dit!("Donne une taille entre 0,1 et 100 000 Mo."))),
        Outil::Volume { lufs } if !entre(*lufs, LUFS_MIN, OUTIL_LUFS_MAX) => Err(refus(&dit!("Donne un volume entre {LUFS_MIN} et {OUTIL_LUFS_MAX} LUFS."))),
        Outil::Vertical { cadrage: Cadrage::Recadrer { x, y } } if !entre(*x, 0.0, 1.0) || !entre(*y, 0.0, 1.0) => Err(refus(dit!("Cet endroit est hors de l'image."))),
        _ => Ok(()),
    }
}

/// Seul ce que le ménage a montré se jette : un fichier d'une source, jamais un rôle d'une vidéo ni un élément de la bibliothèque.
pub(super) fn jeter(fichiers: &[Cible]) -> Result<(), Erreur> {
    cibles(fichiers, JETER_MAX)?;
    if fichiers.iter().all(|f| matches!(f, Cible::Source { .. })) { Ok(()) } else { Err(refus(dit!("Seuls les fichiers montrés par le ménage peuvent être jetés."))) }
}

pub(super) fn envoi(fichiers: &[Cible]) -> Result<(), Erreur> {
    cibles(fichiers, ENVOI_FICHIERS)
}
