//! Les dossiers et fichiers que l'utilisateur vient de choisir ou de déposer. Rien d'autre n'entre.
use regie_langues::dit;
use crate::chemins::reel;
use crate::erreurs::refus;
use regie_formats::bornes::DEPOT_FICHIERS;
use regie_formats::{CodeErreur, Erreur};
use std::collections::VecDeque;
use std::path::PathBuf;

/// Deux dépôts pleins, chaque fichier avec son dossier.
const GARDES: usize = 4 * DEPOT_FICHIERS;

/// Un lieu reste permis jusqu'à la fermeture : un geste raté se refait sans redéposer, et un dépôt sert à plusieurs gestes.
/// Une IA désigne les siens elle-même : lui ouvrir la porte, c'est l'y autoriser (`porte_ia/lots.rs`).
#[derive(Default)]
pub(crate) struct Autorisations(VecDeque<String>);

impl Autorisations {
    pub(crate) fn ajouter(&mut self, lieux: &[PathBuf]) -> Result<Vec<String>, Erreur> {
        if lieux.len() > DEPOT_FICHIERS {
            return Err(refus(CodeErreur::Plein, dit!("Trop de fichiers d'un coup. Dépose-en moins à la fois.")));
        }
        let illisible = || refus(CodeErreur::HorsLimites, dit!("Cet emplacement ne peut pas être lu. Choisis-en un autre."));
        let rendus: Vec<String> = lieux.iter().map(|l| reel(l).and_then(|r| r.into_os_string().into_string().ok()).ok_or_else(illisible)).collect::<Result<_, _>>()?;
        for lieu in &rendus {
            self.0.retain(|deja| deja != lieu);
            self.0.push_back(lieu.clone());
        }
        while self.0.len() > GARDES {
            self.0.pop_front();
        }
        Ok(rendus)
    }

    pub(crate) fn exiger(&self, lieu: &str) -> Result<PathBuf, Erreur> {
        if self.0.iter().any(|l| l == lieu) {
            Ok(PathBuf::from(lieu))
        } else {
            Err(refus(CodeErreur::HorsLimites, dit!("Ce dossier n'a pas été choisi. Désigne-le avec le bouton de choix.")))
        }
    }
}
