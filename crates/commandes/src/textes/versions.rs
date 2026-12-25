//! `textes/<vidéo>/<clé>/<version>.txt` : les octets d'avant chaque écriture, 20 au plus par texte.
use crate::atelier::Atelier;
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::disque;
use crate::fiches::ids;
use crate::horloge::{date, id_date, millis_de};
use crate::reperes::empreinte;
use regie_formats::bornes::VERSIONS_PAR_TEXTE;
use regie_formats::{Erreur, Id, VersionTexte};

fn dossier(video: &Id, chemin: &str) -> String {
    format!("textes/{video}/{}", &empreinte(chemin.as_bytes())[..32])
}

pub(crate) fn fichier(video: &Id, chemin: &str, version: &Id) -> String {
    format!("{}/{version}.txt", dossier(video, chemin))
}

pub(crate) fn garder(atelier: &Atelier, video: &Id, chemin: &str, octets: &[u8]) -> Result<Id, Erreur> {
    let version = id_date();
    ecrire(&morceau(&atelier.racine, &fichier(video, chemin, &version), Sorte::Fichier)?, octets).map_err(disque)?;
    Ok(version)
}

/// 20 versions au plus. `rendue` vient de redevenir le texte lui-même : elle part avant les autres, plus anciennes ou non.
pub(crate) fn borner(atelier: &Atelier, video: &Id, chemin: &str, rendue: Option<&Id>) -> Result<(), Erreur> {
    let mut gardees = ids(&atelier.racine, &dossier(video, chemin), ".txt")?;
    gardees.sort_by_key(|version| Some(version) != rendue);
    for version in gardees.iter().take(gardees.len().saturating_sub(VERSIONS_PAR_TEXTE)) {
        effacer(&morceau(&atelier.racine, &fichier(video, chemin, version), Sorte::Fichier)?).map_err(disque)?;
    }
    Ok(())
}

/// La plus récente d'abord.
pub(crate) fn lister(atelier: &Atelier, video: &Id, chemin: &str) -> Result<Vec<VersionTexte>, Erreur> {
    let mut rendu = Vec::new();
    for id in ids(&atelier.racine, &dossier(video, chemin), ".txt")?.into_iter().rev() {
        let octets = morceau(&atelier.racine, &fichier(video, chemin, &id), Sorte::Fichier)?.metadata().map_err(disque)?.len();
        rendu.push(VersionTexte { le: date(millis_de(&id)), id, octets });
    }
    Ok(rendu)
}
