//! La seule fonction de Régie qui efface un dossier. Elle ne prend pas de chemin, ne suit aucun lien, et garde ce que Régie n'a pas posé.
use super::place::{vrai_dossier, Marque, Place, Trouve, MARQUE};
use crate::atelier::SANS_IMPORTANCE;
use crate::ecriture::{effacer as effacer_fichier, est_temporaire};
use crate::erreurs::{disque, refus};
use crate::horloge::id_date;
use crate::reconnaitre::{compose, genre};
use crate::reperes::empreinte;
use crate::sources::VIDEOS;
use crate::verrou;
use regie_formats::{CodeErreur, Erreur, Genre};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use walkdir::WalkDir;

/// `FichiersGardes` : ce qui n'est pas à nous est à part, dans `Place::garde`.
#[derive(Debug, PartialEq)]
pub(super) enum Issue {
    Efface,
    FichiersGardes,
}

pub(super) fn place_prise() -> Erreur {
    refus(CodeErreur::DemandeInvalide, "Régie range son exemple dans un dossier nommé « exemple », à côté de ses réglages. Il y en a déjà un qu'elle n'a pas créé, et elle n'y touche pas. Déplace-le ou renomme-le, puis recommence.")
}

/// Ce qu'on a déposé dans l'appli, rangé dans `Videos`, reste toujours : l'original a pu être supprimé depuis. Dans le dossier
/// de vidéos de l'exemple, une vidéo, un son ou une image que Régie n'a pas posés restent aussi ; un texte part, c'est en
/// essayant l'éditeur qu'on l'a changé ou créé.
fn a_nous(place: &Place, marque: &Marque, chemin: &Path) -> io::Result<bool> {
    let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
    if SANS_IMPORTANCE.contains(&nom.as_ref()) || est_temporaire(&nom) || chemin.starts_with(&place.ordinateur) {
        return Ok(true);
    }
    if chemin.starts_with(&place.atelier) {
        return Ok(!chemin.starts_with(place.atelier.join(VIDEOS)));
    }
    if genre(chemin) == Genre::Texte {
        return Ok(true);
    }
    let relatif = chemin.strip_prefix(&place.racine).unwrap_or(chemin).components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
    let Some(pose) = marque.poses.get(compose(&relatif).as_ref()) else { return Ok(false) };
    // La taille d'abord : on ne lit en entier que ce qui peut être à nous.
    Ok(chemin.metadata()?.len() == pose.octets && empreinte(&fs::read(chemin)?) == pose.empreinte)
}

/// Continue après une panne : ce qui peut partir part. La marque, retirée en dernier, dit qu'il reste à faire.
fn vider(place: &Place, marque: &Marque) -> io::Result<Issue> {
    let (mut issue, mut panne) = (Issue::Efface, None);
    for entree in WalkDir::new(&place.racine).min_depth(1).follow_links(false).follow_root_links(false).contents_first(true) {
        let fait = entree.map_err(io::Error::from).and_then(|e| {
            if e.file_type().is_dir() {
                return match fs::remove_dir(e.path()) {
                    // Il y reste ce qu'on garde, ou ce qui n'a pas pu partir.
                    Err(reste) if reste.kind() != ErrorKind::DirectoryNotEmpty => Err(reste),
                    _ => Ok(()),
                };
            }
            if e.path() == place.racine.join(MARQUE) {
                return Ok(());
            }
            if e.file_type().is_file() && a_nous(place, marque, e.path())? {
                return effacer_fichier(e.path());
            }
            issue = Issue::FichiersGardes;
            Ok(())
        });
        panne = panne.or(fait.err());
    }
    panne.map_or(Ok(issue), Err)
}

pub(super) fn effacer(place: &Place) -> Result<Issue, Erreur> {
    let marque = match place.regarder()? {
        Trouve::Rien => return Ok(Issue::Efface),
        Trouve::Autre => return Err(place_prise()),
        Trouve::Exemple(marque) => marque,
    };
    if vrai_dossier(&place.atelier) {
        // Une autre fenêtre de Régie y travaille peut-être.
        drop(verrou::prendre(&place.atelier)?);
    }
    let issue = vider(place, &marque).map_err(disque)?;
    if issue == Issue::Efface {
        effacer_fichier(&place.racine.join(MARQUE)).and_then(|()| fs::remove_dir(&place.racine)).map_err(disque)?;
        return Ok(issue);
    }
    // La marque part après : coupé entre les deux, elle ne gêne plus rien.
    let a_part = place.garde.join(id_date().as_str());
    fs::create_dir_all(&place.garde).and_then(|()| fs::rename(&place.racine, &a_part)).and_then(|()| effacer_fichier(&a_part.join(MARQUE))).map_err(disque)?;
    Ok(issue)
}
