//! Sortir des sons de la liste des sons trouvés, et les y remettre. Aucun fichier n'est touché.
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::etat::Etat;
use crate::historique::Changement;
use crate::videos::fait;
use super::releve::lignee;
use regie_formats::bornes::IGNORES_MAX;
use regie_formats::{CodeErreur, Erreur, Fait, Id, SonDesigne, Source};
use regie_langues::dit;
use std::collections::HashSet;
use std::path::Path;

/// Ce que l'utilisateur a retiré d'une source : des sons, ou des sous-dossiers avec tout ce qui y est ou y viendra.
pub(crate) struct Retires<'s>(HashSet<&'s str>);

impl<'s> Retires<'s> {
    pub(crate) fn de(source: &'s Source) -> Self {
        Self(source.sons_retires.iter().map(String::as_str).collect())
    }

    pub(crate) fn couvre(&self, chemin: &str) -> bool {
        lignee(chemin).any(|d| self.0.contains(d))
    }
}

/// Un chemin désigne ce son, ou un sous-dossier : c'est lui qui se note.
pub(crate) fn retirer(etat: &mut Etat, donnees: &Path, sons: &[SonDesigne]) -> Result<Fait, Erreur> {
    let mut voulu = etat.atelier(donnees)?.fiche.clone();
    let (mut retires, mut note) = (0, false);
    for son in sons {
        let dessous = format!("{}/", son.chemin);
        let lus = etat.sons.de(&son.source).map(|lus| lus.fichiers.as_slice()).unwrap_or_default();
        let vises: Vec<&str> = lus.iter().map(|f| f.chemin.as_str()).filter(|c| *c == son.chemin || c.starts_with(&dessous)).collect();
        let suivie = voulu.sources.iter_mut().find(|s| s.id == son.source).filter(|_| !vises.is_empty());
        let Some(suivie) = suivie else {
            return Err(refus(CodeErreur::Introuvable, dit!("Ce son n'est plus dans tes dossiers. Relis-les, puis recommence.")));
        };
        let deja = Retires::de(suivie);
        if deja.couvre(&son.chemin) {
            continue;
        }
        retires += vises.iter().filter(|c| !deja.couvre(c)).count();
        suivie.sons_retires.retain(|c| !c.starts_with(&dessous));
        suivie.sons_retires.push(son.chemin.clone());
        note = true;
    }
    if voulu.sources.iter().any(|s| s.sons_retires.len() > IGNORES_MAX) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Trop de sons sont déjà retirés de ce dossier. Remets-les dans la liste, ou retire le dossier.")));
    }
    let quoi = if retires == 1 { dit!("Son retiré de la liste") } else { dit!("Sons retirés de la liste") };
    let changements = if !note { Vec::new() } else { vec![Changement::Atelier(Box::new(voulu))] };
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
