//! Le rangement de Régie : un dossier que l'utilisateur ouvre et comprend, et dedans, un seul où elle écrit pour elle.
//! Ces noms ne se traduisent pas et ne changent pas : ceux d'un autre ordinateur doivent être les mêmes.
use crate::chemins::{morceau, Sorte};
use crate::ecriture::pas;
use crate::erreurs::disque;
use crate::reconnaitre::compose;
use regie_formats::{Erreur, Rayon};
use std::fs;
use std::path::{Path, PathBuf};

/// Le nom proposé, et celui de sa place dans un dossier qui sert déjà.
pub(crate) const NOM: &str = "Régie";
/// Tout ce que Régie note, et qu'il n'y a pas à ouvrir.
pub(crate) const DONNEES: &str = "Données de Régie";
/// Les vidéos créées dans Régie, et celles qu'on lui dépose : un dossier chacune.
pub(crate) const MES_VIDEOS: &str = "Mes vidéos";
/// Dans un projet de l'utilisateur, les vidéos que Régie y crée : un dossier qui en range, jamais une vidéo.
pub(crate) const NOUVELLES: &str = "Vidéos de Régie";
const BIBLIOTHEQUE: &str = "Bibliothèque";
const RAYONS: [(Rayon, &str); 4] = [(Rayon::Musique, "Musiques"), (Rayon::Bruitage, "Bruitages"), (Rayon::Voix, "Voix"), (Rayon::Image, "Images")];
/// Ce que la boîte à outils fabrique d'un fichier qui ne vient d'aucune source. Créé seulement là.
pub(crate) const SORTIES: &str = "Sorties";
pub(crate) const PRINCIPAL: &str = "atelier.json";
/// Les copies d'export posées dans un projet suivi (`sources/copies.rs`).
pub(crate) const COPIES: &str = "copies.json";
/// Tout ce que Régie écrit dans ses données, à côté du fichier principal. Un dossier de plus s'ajoute ici : sinon il ne se sauvegarde pas.
pub(crate) const D_ELLE: [&str; 11] = ["automations", "bibliotheque", "couvertures", "fiches", "historique", "idees", "montages", "paroles", "polices", "questions", "textes"];

/// Le dossier d'une vidéo, dans l'ordre où on la fabrique : les chiffres le gardent dans le Finder et dans l'Explorateur.
pub(crate) const SCRIPT: &str = "1 Script";
pub(crate) const MONTAGE: &str = "5 Montage";
pub(crate) const PUBLICATION: &str = "6 Publication";
pub(crate) const D_UNE_VIDEO: [&str; 6] = [SCRIPT, "2 Images", "3 Clips", "4 Voix et sons", MONTAGE, PUBLICATION];

/// Les dossiers de la bibliothèque, celui de `rayon` d'abord.
pub(crate) fn rayons(rayon: Rayon) -> impl Iterator<Item = String> {
    let ranges = RAYONS.iter().filter(move |(r, _)| *r == rayon).chain(RAYONS.iter().filter(move |(r, _)| *r != rayon));
    ranges.map(|(_, nom)| format!("{BIBLIOTHEQUE}/{nom}"))
}

/// Le dossier que l'utilisateur a choisi, vu de celui des données.
pub(crate) fn lieu(racine: &Path) -> &Path {
    racine.parent().unwrap_or(racine)
}

/// Vrai aussi pour un atelier d'avant ce rangement, qui avait tout en haut.
pub(crate) fn est_un_atelier(dossier: &Path) -> bool {
    dossier.join(DONNEES).join(PRINCIPAL).is_file() || dossier.join(PRINCIPAL).is_file()
}

/// Le dossier choisi, même quand on désigne celui des données : le prendre au mot en créerait un second dedans.
pub(crate) fn choisi(chemin: PathBuf) -> PathBuf {
    let donnees = chemin.file_name().is_some_and(|nom| est(&nom.to_string_lossy(), DONNEES)) && chemin.join(PRINCIPAL).is_file();
    if donnees { lieu(&chemin).to_owned() } else { chemin }
}

/// Un disque exFAT rend les accents décomposés.
pub(crate) fn est(nom: &str, attendu: &str) -> bool {
    compose(nom) == attendu
}

/// Resté vide, il ne dit pas que quelqu'un s'est servi du dossier : une création coupée en laisse.
pub(super) fn est_a_nous(nom: &str) -> bool {
    [DONNEES, MES_VIDEOS, BIBLIOTHEQUE].into_iter().chain(RAYONS.map(|(_, nom)| nom)).any(|attendu| est(nom, attendu))
}

/// À la casse près : sur un Mac ou sous Windows, c'est le même dossier.
pub(crate) fn est_le_rangeur(nom: &str) -> bool {
    compose(nom).to_lowercase() == NOUVELLES.to_lowercase()
}

/// Un dossier de `lieu`, créé au besoin. Refuse un lien : ce qu'il y a au bout n'est pas à nous.
pub(crate) fn creer(lieu: &Path, relatif: &str) -> Result<PathBuf, Erreur> {
    let dossier = morceau(lieu, relatif, Sorte::Dossier)?;
    pas().and_then(|()| fs::create_dir_all(&dossier)).map_err(disque)?;
    Ok(dossier)
}

/// Ceux qu'on ouvre soi-même.
pub(super) fn creer_les_visibles(lieu: &Path) -> Result<(), Erreur> {
    creer(lieu, MES_VIDEOS)?;
    creer(lieu, BIBLIOTHEQUE)?;
    rayons(Rayon::Musique).try_for_each(|rayon| creer(lieu, &rayon).map(drop))
}
