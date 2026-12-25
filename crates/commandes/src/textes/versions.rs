//! `textes/<vidéo>/<clé>/<version>.txt` : les octets d'avant chaque écriture, 20 au plus par texte.
use crate::atelier::Atelier;
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::disque;
use crate::fiches::noms;
use crate::horloge::{date, id_date, millis_de};
use crate::reperes::empreinte;
use regie_formats::bornes::VERSIONS_PAR_TEXTE;
use regie_formats::{Erreur, Id, VersionTexte};
use std::path::PathBuf;

fn dossier(atelier: &Atelier, video: &Id, chemin: &str) -> PathBuf {
    let cle = empreinte(chemin.as_bytes());
    atelier.racine.join("textes").join(video.as_str()).join(&cle[..32])
}

pub(crate) fn fichier(atelier: &Atelier, video: &Id, chemin: &str, version: &Id) -> PathBuf {
    dossier(atelier, video, chemin).join(format!("{version}.txt"))
}

pub(crate) fn garder(atelier: &Atelier, video: &Id, chemin: &str, octets: &[u8]) -> Result<Id, Erreur> {
    let version = id_date();
    ecrire(&fichier(atelier, video, chemin, &version), octets).map_err(disque)?;
    let dossier = dossier(atelier, video, chemin);
    let gardees = noms(&dossier)?;
    for nom in gardees.iter().take(gardees.len().saturating_sub(VERSIONS_PAR_TEXTE)) {
        effacer(&dossier.join(nom)).map_err(disque)?;
    }
    Ok(version)
}

/// La plus récente d'abord.
pub(crate) fn lister(atelier: &Atelier, video: &Id, chemin: &str) -> Result<Vec<VersionTexte>, Erreur> {
    let dossier = dossier(atelier, video, chemin);
    let mut rendu = Vec::new();
    for nom in noms(&dossier)?.iter().rev() {
        let Some(Ok(id)) = nom.strip_suffix(".txt").map(|s| Id::try_from(s.to_owned())) else { continue };
        let octets = std::fs::metadata(dossier.join(nom)).map_err(disque)?.len();
        rendu.push(VersionTexte { le: date(millis_de(&id)), id, octets });
    }
    Ok(rendu)
}
