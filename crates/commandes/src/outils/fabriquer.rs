//! Écrire à côté de l'original sans rien casser : entier ou absent, et jamais à la place d'un autre fichier.
use regie_langues::dit;
use super::faire::Contexte;
use crate::atelier::SORTIES;
use crate::cibles::Choisi;
use crate::ecriture::{nom_a_cote, remettre_au_disque, retirer_temporaire};
use crate::emporter::poser_entier;
use crate::erreurs::{disque, refus};
use crate::etat;
use crate::pose::place;
use crate::sources::{dossier_de_l_atelier, Trace};
use regie_formats::{CodeErreur, Erreur, Rangement};
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Une clé protégée, un DVD, un dossier partagé qu'on ne fait que lire.
fn ecriture_refusee(dossier: &Path) -> Result<bool, Erreur> {
    let essai = nom_a_cote(dossier);
    match File::create_new(&essai) {
        Ok(_) => {
            retirer_temporaire(&essai);
            Ok(false)
        }
        Err(panne) if matches!(panne.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) => Ok(true),
        Err(panne) => Err(disque(panne)),
    }
}

/// À côté de l'original s'il est dans une source et qu'on peut y écrire, sinon dans `Sorties/` du dossier de Régie.
fn dossier(contexte: &Contexte, original: &Path) -> Result<(PathBuf, Rangement), Erreur> {
    let lieu = {
        let mut etat = etat::ouvrir(&contexte.etat)?;
        let sources = etat.sources();
        let atelier = etat.atelier(&contexte.donnees)?;
        if let Some(parent) = original.parent().filter(|p| atelier.fiche.sources.iter().any(|s| sources.racine(&s.id).is_ok_and(|r| p.starts_with(r)))) {
            if !ecriture_refusee(parent)? {
                return Ok((parent.to_owned(), Rangement::ACote));
            }
        }
        atelier.lieu().to_owned()
    };
    Ok((dossier_de_l_atelier(&lieu, SORTIES)?, Rangement::Sorties))
}

/// `besoin` : les octets attendus. `ecrire` remplit le fichier qu'on lui donne ; il ne prend son nom que si l'original est resté
/// le même pendant ce temps.
pub(super) fn fabriquer(contexte: &Contexte, choisi: &Choisi, nom: &str, besoin: u64, ecrire: impl FnOnce(&Path) -> Result<(), Erreur>) -> Result<(PathBuf, Rangement), Erreur> {
    let (dossier, rangement) = dossier(contexte, &choisi.chemin)?;
    place::verifier(&[(&dossier, besoin)])?;
    let chemin = poser_entier(&dossier, nom, |a_cote| {
        ecrire(a_cote)?;
        File::options().write(true).open(a_cote).and_then(|f| remettre_au_disque(&f)).map_err(disque)?;
        let intact = choisi.chemin.metadata().is_ok_and(|m| Trace::new(&m) == choisi.trace);
        intact.then_some(()).ok_or_else(|| refus(CodeErreur::ChangeAilleurs, dit!("Le fichier a changé pendant la préparation. Recommence quand il est fini.")))
    })?;
    Ok((chemin, rangement))
}
