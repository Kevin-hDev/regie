//! Le fichier `metricool.json` : la dernière lecture et les réponses de l'utilisateur. Tant qu'il est là, Metricool est connecté.
use regie_langues::dit;
use crate::chemins::lire_borne;
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{disque, refus};
use crate::horloge::nouvel_id;
use crate::journal::Ligne;
use crate::Regie;
use regie_formats::bornes::METRICOOL_OCTETS;
use regie_formats::{CodeErreur, CopieMetricool, Erreur};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

fn chemin(regie: &Regie) -> PathBuf {
    regie.lieux.donnees.join("metricool.json")
}

pub(super) fn lire(regie: &Regie) -> Result<Option<CopieMetricool>, Erreur> {
    let octets = match lire_borne(&chemin(regie), METRICOOL_OCTETS) {
        Ok(octets) => octets,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(None),
        Err(panne) if panne.kind() == ErrorKind::FileTooLarge => Vec::new(),
        Err(panne) => return Err(disque(panne)),
    };
    let copie = serde_json::from_slice(&octets).ok();
    if copie.is_none() {
        // Une copie : l'original est chez Metricool, l'utilisateur le reconnecte.
        fs::rename(chemin(regie), regie.lieux.donnees.join("metricool.illisible.json")).map_err(disque)?;
        regie.journal.noter(Ligne { op: &nouvel_id(), evenement: "metricool_illisible", action: None, detail: None });
    }
    Ok(copie)
}

pub(super) fn garder(regie: &Regie, copie: &CopieMetricool) -> Result<(), Erreur> {
    let octets = serde_json::to_vec(copie).map_err(|e| disque(e.into()))?;
    if octets.len() as u64 > METRICOOL_OCTETS {
        return Err(refus(CodeErreur::Plein, dit!("Tes publications contiennent trop de texte en tout pour Régie.")));
    }
    ecrire(&chemin(regie), &octets).map_err(disque)
}

pub(super) fn retirer(regie: &Regie) -> Result<(), Erreur> {
    effacer(&chemin(regie)).map_err(disque)
}
