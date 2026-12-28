//! `textes/<vidéo>/<clé>/<version>.txt` : les octets d'avant chaque écriture. Une IA a ses places et l'utilisateur les siennes ;
//! le nom d'une version dit qui en a écrit le texte.
use crate::atelier::Atelier;
use crate::auteur::DE_L_IA;
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{disque, ranger_plus_tard};
use crate::fiches::ids;
use crate::horloge::{age_ms, date, id_date, millis_de};
use crate::reperes::empreinte;
use regie_formats::bornes::{IA_VERSIONS_PAR_TEXTE, VERSIONS_PAR_TEXTE};
use regie_formats::{Erreur, Id, VersionTexte};

const CLE: usize = 32;
/// À côté des versions : l'empreinte du texte d'à présent, si c'est une IA qui l'a écrit.
const ACTUEL: &str = "ia.sha256";

fn dossier(video: &Id, chemin: &str) -> String {
    format!("textes/{video}/{}", &empreinte(chemin.as_bytes())[..CLE])
}

pub(crate) fn fichier(video: &Id, chemin: &str, version: &Id) -> String {
    format!("{}/{version}.txt", dossier(video, chemin))
}

/// Le nom que `fichier` donne à une version, quel que soit le texte.
pub(crate) fn est_une_version(relatif: &str) -> bool {
    let id = |texte: &str| Id::try_from(texte.to_owned()).is_ok();
    let ["textes", video, cle, nom] = relatif.split('/').collect::<Vec<_>>()[..] else { return false };
    id(video) && cle.len() == CLE && cle.bytes().all(|o| matches!(o, b'0'..=b'9' | b'a'..=b'f')) && (nom == ACTUEL || nom.strip_suffix(".txt").is_some_and(id))
}

/// Dit si `texte`, l'empreinte de celui qui s'écrit ou de la version remise, est d'une IA. Une vieille marque ne vaut que pour le
/// texte qu'elle nomme : elle n'arrête pas l'utilisateur.
pub(crate) fn signer(atelier: &Atelier, video: &Id, chemin: &str, d_une_ia: bool, texte: &str) -> Result<(), Erreur> {
    let marque = morceau(&atelier.racine, &format!("{}/{ACTUEL}", dossier(video, chemin)), Sorte::Fichier)?;
    if d_une_ia {
        return ecrire(&marque, texte.as_bytes()).map_err(disque);
    }
    ranger_plus_tard(effacer(&marque).map_err(disque));
    Ok(())
}

pub(crate) fn est_d_une_ia(version: &Id) -> bool {
    version.as_str().ends_with(DE_L_IA)
}

/// `octets` est le texte d'à présent. Changé hors de Régie, il est à l'utilisateur.
pub(crate) fn garder(atelier: &Atelier, video: &Id, chemin: &str, octets: &[u8]) -> Result<Id, Erreur> {
    let marque = lire_morceau(&atelier.racine, &format!("{}/{ACTUEL}", dossier(video, chemin)), 64).ok().flatten();
    let mut version = id_date();
    if marque.is_some_and(|marque| marque == empreinte(octets).as_bytes()) {
        // Régie a fait ce nom, et une marque de plus y tient.
        version = Id::try_from(format!("{version}{DE_L_IA}")).unwrap_or(version);
    }
    ecrire(&morceau(&atelier.racine, &fichier(video, chemin, &version), Sorte::Fichier)?, octets).map_err(disque)?;
    Ok(version)
}

pub(crate) fn retirer(atelier: &Atelier, video: &Id, chemin: &str, version: &Id) -> Result<(), Erreur> {
    effacer(&morceau(&atelier.racine, &fichier(video, chemin, version), Sorte::Fichier)?).map_err(disque)
}

/// Celles qui se gardent, la plus récente d'abord : 20 à l'utilisateur, 10 à une IA. En trop, une version sans date sûre part avant
/// les autres.
fn gardees(atelier: &Atelier, video: &Id, chemin: &str) -> Result<Vec<Id>, Erreur> {
    let mut versions = ids(&atelier.racine, &dossier(video, chemin), ".txt")?;
    versions.reverse();
    versions.sort_by_key(|version| age_ms(version).is_none());
    let (mut siennes, mut de_l_ia) = (0, 0);
    versions.retain(|version| {
        let (rang, places) = if est_d_une_ia(version) { (&mut de_l_ia, IA_VERSIONS_PAR_TEXTE) } else { (&mut siennes, VERSIONS_PAR_TEXTE) };
        *rang += 1;
        *rang <= places
    });
    versions.sort_by(|a, b| b.cmp(a));
    Ok(versions)
}

/// `rendue` vient de redevenir le texte lui-même : elle s'en va. Gardée, une IA qui écrit et annule en boucle en laisserait une
/// copie à chaque tour, à la place des autres versions de l'utilisateur.
pub(crate) fn borner(atelier: &Atelier, video: &Id, chemin: &str, rendue: Option<&Id>) -> Result<(), Erreur> {
    if let Some(rendue) = rendue {
        retirer(atelier, video, chemin, rendue)?;
    }
    let gardees = gardees(atelier, video, chemin)?;
    let toutes = ids(&atelier.racine, &dossier(video, chemin), ".txt")?;
    toutes.iter().filter(|version| !gardees.contains(version)).try_for_each(|version| retirer(atelier, video, chemin, version))
}

/// La plus récente d'abord.
pub(crate) fn lister(atelier: &Atelier, video: &Id, chemin: &str) -> Result<Vec<VersionTexte>, Erreur> {
    let mut rendu = Vec::new();
    for id in gardees(atelier, video, chemin)? {
        let octets = morceau(&atelier.racine, &fichier(video, chemin, &id), Sorte::Fichier)?.metadata().map_err(disque)?.len();
        rendu.push(VersionTexte { le: date(millis_de(&id)), id, octets });
    }
    Ok(rendu)
}
