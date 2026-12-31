//! La seule fonction de Régie qui efface un dossier. Elle ne prend pas de chemin, ne suit aucun lien, et met à part ce que Régie n'a pas écrit.
use regie_langues::dit;
use super::place::{vrai_dossier, Marque, Place, Pose, Trouve, MARQUE};
use crate::atelier::{COPIES, DONNEES, MES_VIDEOS, PRINCIPAL, SANS_IMPORTANCE};
use crate::chemins::lire_borne;
use crate::ecriture::{effacer as effacer_fichier, effacer_dossier, est_temporaire};
use crate::erreurs::{disque, refus};
use crate::horloge::id_date;
use crate::reconnaitre::{compose, genre};
use crate::reperes::empreinte;
use crate::textes::versions::est_une_version;
use crate::{automations, bibliotheque, couvertures, fiches, historique, idees, journal, paroles, questions, reglages, verrou};
use regie_formats::bornes::ACTION_OCTETS;
use regie_formats::{CodeErreur, Erreur, Genre, Id};
use serde::Deserialize;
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
    refus(CodeErreur::DemandeInvalide, dit!("Régie range son exemple dans un dossier nommé « exemple », à côté de ses réglages. Il y en a déjà un qu'elle n'a pas créé, et elle n'y touche pas. Déplace-le ou renomme-le, puis recommence."))
}

/// Une fiche et une action portent leur propre identifiant, des paroles celui de leur vidéo : un fichier de l'utilisateur qui en
/// aurait le nom ne l'a pas.
#[derive(Deserialize)]
struct Signe {
    id: Option<Id>,
    video: Option<Id>,
}

/// Ce que Régie écrit dans un atelier, à la place et sous le nom exacts qu'elle lui donne. Une vidéo déposée n'en est pas :
/// elle est à l'utilisateur, qui a pu supprimer l'original depuis. Un script où il a écrit est à lui aussi.
fn ecrit_dans_l_atelier(chemin: &Path, relatif: &str) -> io::Result<bool> {
    // Une image sous ce nom n'est à Régie que si elle est celle que son nom annonce.
    if let Some(annoncee) = couvertures::empreinte_annoncee(relatif) {
        return match lire_borne(chemin, couvertures::OCTETS) {
            Err(panne) if panne.kind() == ErrorKind::FileTooLarge => Ok(false),
            lu => Ok(empreinte(&lu?) == annoncee),
        };
    }
    if relatif == PRINCIPAL || relatif == COPIES || est_une_version(relatif) {
        return Ok(true);
    }
    let id = relatif.rsplit('/').next().and_then(|nom| Id::try_from(nom.strip_suffix(".json")?.to_owned()).ok());
    let Some(id) = id else { return Ok(false) };
    let dites = relatif == paroles::chemin(&id);
    if !(dites || relatif == fiches::chemin(&id) || relatif == bibliotheque::chemin(&id) || relatif == idees::chemin(&id) || relatif == questions::chemin(&id) || relatif == automations::chemin(&id) || historique::est_une_action(relatif, &id)) {
        return Ok(false);
    }
    match lire_borne(chemin, ACTION_OCTETS) {
        Err(panne) if panne.kind() == ErrorKind::FileTooLarge => Ok(false),
        lu => Ok(serde_json::from_slice::<Signe>(&lu?).is_ok_and(|signe| if dites { signe.video } else { signe.id } == Some(id))),
    }
}

/// Dans le dossier de vidéos de l'exemple, un texte posé par Régie part même retouché : c'est en essayant l'éditeur qu'on l'a
/// changé. Un texte vide n'a rien à perdre. Tout le reste est à l'utilisateur.
fn a_nous(place: &Place, marque: &Marque, chemin: &Path) -> io::Result<bool> {
    let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
    if SANS_IMPORTANCE.contains(&nom.as_ref()) || est_temporaire(&nom) {
        return Ok(true);
    }
    let depuis = |dossier: &Path| Some(chemin.strip_prefix(dossier).ok()?.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"));
    let pose = depuis(&place.racine).and_then(|relatif| marque.poses.get(compose(&relatif).as_ref()));
    // La taille d'abord : on ne lit en entier que ce qui peut être à nous.
    let intacte = |pose: &Pose| Ok::<_, io::Error>(chemin.metadata()?.len() == pose.octets && empreinte(&fs::read(chemin)?) == pose.empreinte);
    let texte_vide = || Ok::<_, io::Error>(genre(chemin) == Genre::Texte && chemin.metadata()?.len() == 0);
    if let Some(relatif) = depuis(&place.atelier) {
        let relatif = compose(&relatif);
        if relatif.starts_with(&format!("{MES_VIDEOS}/")) {
            return texte_vide();
        }
        let note = relatif.strip_prefix(DONNEES).and_then(|reste| reste.strip_prefix('/')).unwrap_or(&relatif);
        return pose.map_or_else(|| ecrit_dans_l_atelier(chemin, note), intacte);
    }
    if let Some(relatif) = depuis(&place.ordinateur) {
        return Ok(relatif == reglages::NOM || relatif == journal::NOM || historique::est_une_intention(&relatif));
    }
    match pose {
        None => texte_vide(),
        Some(pose) => Ok(genre(chemin) == Genre::Texte || intacte(pose)?),
    }
}

/// Continue après une panne : ce qui peut partir part. La marque, retirée en dernier, dit qu'il reste à faire.
fn vider(place: &Place, marque: &Marque) -> io::Result<()> {
    let mut panne = None;
    for entree in WalkDir::new(&place.racine).min_depth(1).follow_links(false).follow_root_links(false).contents_first(true) {
        let fait = entree.map_err(io::Error::from).and_then(|e| {
            if e.file_type().is_dir() {
                return match effacer_dossier(e.path()) {
                    // Il y reste ce qu'on garde, ou ce qui n'a pas pu partir.
                    Err(reste) if reste.kind() != ErrorKind::DirectoryNotEmpty => Err(reste),
                    _ => Ok(()),
                };
            }
            if e.path() != place.racine.join(MARQUE) && e.file_type().is_file() && a_nous(place, marque, e.path())? {
                return effacer_fichier(e.path());
            }
            Ok(())
        });
        // Déjà parti : sur un disque exFAT, le Mac retire lui-même `._film.mp4` avec `film.mp4`.
        panne = panne.or(fait.err().filter(|p| p.kind() != ErrorKind::NotFound));
    }
    panne.map_or(Ok(()), Err)
}

/// Ce que le disque montre, pas ce qu'on croit avoir effacé : la marque partie, un dossier non vide ne se dirait plus à nous.
fn il_reste(place: &Place) -> io::Result<bool> {
    for entree in fs::read_dir(&place.racine)? {
        let nom = entree?.file_name();
        if nom != MARQUE && nom.to_string_lossy().strip_prefix("._") != Some(MARQUE) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn effacer(place: &Place) -> Result<Issue, Erreur> {
    let marque = match place.regarder()? {
        Trouve::Rien => return Ok(Issue::Efface),
        Trouve::Autre => return Err(place_prise()),
        Trouve::Exemple(marque) => marque,
    };
    // Une autre fenêtre de Régie y travaille peut-être. Le verrou est avec les notes, dans l'atelier même s'il date d'avant leur dossier.
    if let Some(notes) = [place.atelier.join(DONNEES), place.atelier.clone()].iter().find(|dossier| vrai_dossier(dossier)) {
        drop(verrou::prendre(notes)?);
    }
    vider(place, &marque).map_err(disque)?;
    if !il_reste(place).map_err(disque)? {
        effacer_fichier(&place.racine.join(MARQUE)).and_then(|()| effacer_dossier(&place.racine)).map_err(disque)?;
        return Ok(Issue::Efface);
    }
    // La marque part après : coupé entre les deux, elle ne gêne plus rien.
    let a_part = place.garde.join(id_date().as_str());
    fs::create_dir_all(&place.garde).and_then(|()| fs::rename(&place.racine, &a_part)).and_then(|()| effacer_fichier(&a_part.join(MARQUE))).map_err(disque)?;
    Ok(Issue::FichiersGardes)
}
