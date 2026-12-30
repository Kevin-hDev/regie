//! Sortir des sons de la liste des sons trouvés, et les y remettre. Aucun fichier n'est touché.
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::etat::Etat;
use crate::historique::Changement;
use crate::videos::fait;
use regie_formats::bornes::IGNORES_MAX;
use regie_formats::{CodeErreur, Erreur, Fait, Id, SonDesigne};
use regie_langues::dit;
use std::collections::HashSet;
use std::path::Path;

/// Un chemin désigne ce son, ou le sous-dossier de tous ceux qu'on a lus dessous.
pub(crate) fn retirer(etat: &mut Etat, donnees: &Path, sons: &[SonDesigne]) -> Result<Fait, Erreur> {
    let mut voulu = etat.atelier(donnees)?.fiche.clone();
    let mut retires = 0;
    let mut deja: Vec<HashSet<String>> = voulu.sources.iter().map(|s| s.sons_retires.iter().cloned().collect()).collect();
    for son in sons {
        let dessous = format!("{}/", son.chemin);
        let lus = etat.sons.de(&son.source).map(|lus| lus.fichiers.as_slice()).unwrap_or_default();
        let vises: Vec<&str> = lus.iter().map(|f| f.chemin.as_str()).filter(|c| *c == son.chemin || c.starts_with(&dessous)).collect();
        let rang = voulu.sources.iter().position(|s| s.id == son.source).filter(|_| !vises.is_empty());
        let Some(rang) = rang else {
            return Err(refus(CodeErreur::Introuvable, dit!("Ce son n'est plus dans tes dossiers. Relis-les, puis recommence.")));
        };
        for chemin in vises {
            if deja[rang].insert(chemin.to_owned()) {
                voulu.sources[rang].sons_retires.push(chemin.to_owned());
                retires += 1;
            }
        }
    }
    if voulu.sources.iter().any(|s| s.sons_retires.len() > IGNORES_MAX) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Trop de sons sont déjà retirés de ce dossier. Remets-les dans la liste, ou retire le dossier.")));
    }
    let quoi = if retires == 1 { dit!("Son retiré de la liste") } else { dit!("Sons retirés de la liste") };
    let changements = if retires == 0 { Vec::new() } else { vec![Changement::Atelier(Box::new(voulu))] };
    fait(etat.atelier(donnees)?, quoi.into(), None, changements)
}

pub(crate) fn rendre(atelier: &mut Atelier, source: &Id) -> Result<Fait, Erreur> {
    let mut voulu = atelier.fiche.clone();
    let Some(suivie) = voulu.sources.iter_mut().find(|s| s.id == *source) else {
        return Err(refus(CodeErreur::Introuvable, dit!("Ce dossier de vidéos n'est plus dans la liste.")));
    };
    let changements = if std::mem::take(&mut suivie.sons_retires).is_empty() { Vec::new() } else { vec![Changement::Atelier(Box::new(voulu))] };
    fait(atelier, dit!("Sons remis dans la liste").into(), None, changements)
}
