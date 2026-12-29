//! Un morceau de la vidéo que la page fabrique : `export/<travail>?p=<place>&i=<image>`. Rien n'y désigne un fichier : c'est Régie
//! qui sait où l'écrire. La même lecture dans la fenêtre et au banc.

/// Celui d'un identifiant de Régie.
const TRAVAIL_MAX: usize = 40;

#[derive(Debug, PartialEq, Eq)]
pub struct Envoi {
    pub travail: String,
    pub place: u64,
    pub image: u32,
}

/// `chemin` : celui de l'adresse, encodé ou non. `None` : ce n'est pas l'adresse d'un envoi.
pub fn envoi(chemin: &str, demande: Option<&str>) -> Option<Envoi> {
    let lu = crate::adresse(chemin)?;
    let travail = lu.strip_prefix("export/")?;
    if travail.is_empty() || travail.len() > TRAVAIL_MAX || !travail.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') {
        return None;
    }
    let (place, image) = demande?.strip_prefix("p=")?.split_once("&i=")?;
    Some(Envoi { travail: travail.to_owned(), place: nombre(place)?.parse().ok()?, image: nombre(image)?.parse().ok()? })
}

/// Des chiffres seulement : `parse` accepterait aussi un signe devant.
fn nombre(texte: &str) -> Option<&str> {
    texte.bytes().all(|c| c.is_ascii_digit()).then_some(texte)
}

/// Le statut HTTP d'un morceau reçu, et rien d'autre : la page n'a pas besoin de plus.
pub fn repondre(statut: u16) -> crate::Reponse {
    crate::vide(statut, Vec::new())
}
