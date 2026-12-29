//! Un morceau de ce que la page fabrique : `export/<travail>?p=<place>&i=<image>` pour une vidéo, `prise/<prise>?p=<place>` pour
//! une voix. Rien n'y désigne un fichier : c'est Régie qui sait où l'écrire. La même lecture dans la fenêtre et au banc.

/// Celui d'un identifiant de Régie.
const ID_MAX: usize = 40;

#[derive(Debug, PartialEq, Eq)]
pub enum Envoi {
    Export { travail: String, place: u64, image: u32 },
    Prise { prise: String, place: u64 },
}

/// `chemin` : celui de l'adresse, encodé ou non. `None` : ce n'est pas l'adresse d'un envoi.
pub fn envoi(chemin: &str, demande: Option<&str>) -> Option<Envoi> {
    let lu = crate::adresse(chemin)?;
    let (sorte, id) = lu.split_once('/')?;
    if id.is_empty() || id.len() > ID_MAX || !id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') {
        return None;
    }
    let (id, place) = (id.to_owned(), demande?.strip_prefix("p=")?);
    match sorte {
        "export" => {
            let (place, image) = place.split_once("&i=")?;
            Some(Envoi::Export { travail: id, place: nombre(place)?.parse().ok()?, image: nombre(image)?.parse().ok()? })
        }
        "prise" => Some(Envoi::Prise { prise: id, place: nombre(place)?.parse().ok()? }),
        _ => None,
    }
}

/// Des chiffres seulement : `parse` accepterait aussi un signe devant.
fn nombre(texte: &str) -> Option<&str> {
    texte.bytes().all(|c| c.is_ascii_digit()).then_some(texte)
}

/// Le statut HTTP d'un morceau reçu, et rien d'autre : la page n'a pas besoin de plus.
pub fn repondre(statut: u16) -> crate::Reponse {
    crate::vide(statut, Vec::new())
}
