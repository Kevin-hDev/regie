//! L'envoi au téléphone : une page ouverte sur le Wi-Fi, le temps de prendre les fichiers.
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct EnvoiVu {
    /// À taper dans le téléphone si le code ne se scanne pas.
    pub adresse: String,
    /// Le code à scanner : une ligne par rangée, `1` pour un carré noir, sans la marge blanche qu'il lui faut autour.
    pub code: Vec<String>,
    /// La page se ferme toute seule à cet instant.
    pub ferme_le: String,
    pub fichiers: Vec<String>,
    /// La légende d'une vidéo part avec elle.
    pub legende: bool,
    /// Un appareil a ouvert la page.
    pub ouvert: bool,
}
