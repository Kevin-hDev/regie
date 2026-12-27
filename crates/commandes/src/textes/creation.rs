//! Créer un texte vide à côté d'une vidéo, sans jamais passer par-dessus un fichier.
use regie_langues::dit;
use crate::atelier::{self, Atelier};
use crate::chemins::resoudre;
use crate::erreurs::{disque, refus};
use crate::etat::Sources;
use crate::historique::{self, Changement, Defaire, Entree};
use crate::horloge::maintenant;
use crate::reperes::{empreinte, repere};
use regie_formats::{CodeErreur, Erreur, FichierVu, Genre, Id, Piece, Role};
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Ce que Windows refuse dans un nom de fichier.
pub(crate) const SIGNES_REFUSES: [char; 9] = ['/', '\\', '<', '>', ':', '"', '|', '?', '*'];

/// Windows y voit un appareil, pas un fichier, même au fond d'un dossier.
pub(crate) fn nom_reserve(nom: &str) -> bool {
    let souche = nom.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let numerote = |p: &str| souche.strip_prefix(p).is_some_and(|n| matches!(n.as_bytes(), [b'0'..=b'9']) || matches!(n, "¹" | "²" | "³"));
    matches!(souche.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") || numerote("COM") || numerote("LPT")
}

/// Un nom qui marche sur Mac comme sur Windows, puisqu'un atelier passe de l'un à l'autre.
pub(crate) fn nom_permis(nom: &str) -> bool {
    !(nom_reserve(nom) || nom.contains(SIGNES_REFUSES) || nom.chars().any(char::is_control) || nom.starts_with('.') || nom.ends_with(['.', ' ']))
}

fn nom_complet(nom: &str) -> Result<String, Erreur> {
    if !nom_permis(nom) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce nom ne peut pas servir pour un fichier. Évite les signes comme / \\ : * ? \" < > |, et ne finis ni par un point ni par une espace.")));
    }
    Ok(if super::est_texte(Path::new(nom)) { nom.into() } else { format!("{nom}.txt") })
}

/// Où créer ce texte, et ce chemin depuis la source : dans « 1 Script » ou « 6 Publication » quand la vidéo est rangée ainsi.
fn place(racine: PathBuf, video: &str, role: Option<Role>) -> Result<(PathBuf, String), Erreur> {
    if video.is_empty() {
        return Ok((racine, String::new()));
    }
    let range = match role {
        Some(Role::Script) => Some(atelier::SCRIPT),
        Some(Role::Legende) => Some(atelier::PUBLICATION),
        _ => None,
    };
    let range = range.map(|nom| format!("{video}/{nom}")).and_then(|d| Some((resoudre(&racine, &d).ok().filter(|p| p.is_dir())?, format!("{d}/"))));
    range.map_or_else(|| Ok((resoudre(&racine, video)?, format!("{video}/"))), Ok)
}

pub(crate) fn creer(atelier: &mut Atelier, sources: &Sources, video: &Id, nom: &str, role: Option<Role>) -> Result<FichierVu, Erreur> {
    let fiche = atelier.video(video)?.clone();
    let nom = nom_complet(nom)?;
    let (dossier, depuis) = place(sources.racine(&fiche.source)?, &fiche.dossier, role)?;
    let relatif = format!("{depuis}{nom}");
    let fichier = dossier.join(&nom);
    File::create_new(&fichier).map_err(|panne| match panne.kind() {
        ErrorKind::AlreadyExists => refus(CodeErreur::DemandeInvalide, dit!("Un fichier porte déjà ce nom. Choisis-en un autre.")),
        _ => disque(panne),
    })?;
    let mut changements = Vec::new();
    if let Some(role) = role {
        let mut voulue = fiche.clone();
        voulue.pieces.insert(role, Piece { chemin: relatif.clone(), repere: repere(&fichier).map_err(disque)?, choisi: true });
        changements.push(Changement::Fiche(video.clone(), Some(Box::new(voulue))));
    }
    let defaire = Defaire::Cree { video: video.clone(), chemin: relatif.clone(), apres: empreinte(b"") };
    if let Err(echec) = historique::inscrire(atelier, Entree::nouvelle(dit!("Texte créé"), Some(video.clone()), vec![defaire]), changements) {
        // Déjà notée, l'action se finira, et la fiche désignera ce fichier. Sinon, il ne doit pas rester.
        if !historique::en_suspens(atelier) {
            crate::ecriture::effacer(&fichier).map_err(disque)?;
        }
        return Err(echec);
    }
    Ok(FichierVu { chemin: relatif, nom, genre: Genre::Texte, octets: 0, modifie_le: maintenant(), role, adresse: None })
}
