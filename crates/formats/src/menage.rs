//! Le ménage du disque. Régie montre, l'utilisateur coche ; rien n'est coché d'avance.
use crate::{Cible, Genre};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FichierTrouve {
    /// `Cible::Source` : c'est ce qu'on redonne pour le montrer ou le jeter.
    pub fichier: Cible,
    pub nom: String,
    /// Le nom de la source, puis les dossiers traversés : « Rushs / Décembre ».
    pub place: String,
    pub genre: Genre,
    pub octets: u64,
    pub modifie_le: String,
    /// Le titre de la vidéo qui s'en sert : il ne peut pas être jeté.
    pub utilise_par: Option<String>,
}

/// Des fichiers au contenu identique, comparé en entier.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Doublon {
    /// Le poids d'un seul.
    pub octets: u64,
    pub exemplaires: Vec<FichierTrouve>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct BilanMenage {
    pub fait_le: String,
    /// Le plus de place à récupérer d'abord.
    pub doublons: Vec<Doublon>,
    /// Les gros fichiers dont aucune vidéo ne se sert et que personne n'a modifiés depuis longtemps, le plus gros d'abord.
    pub oublies: Vec<FichierTrouve>,
    /// Ce qui n'a pas été regardé : le nom des sources débranchées, trop grandes, ou dont un fichier n'a pas pu être lu.
    pub incompletes: Vec<String>,
    /// Vrai : il y en avait trop pour tout montrer.
    pub tronque: bool,
}

/// Ce que Régie garde pour elle, en octets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Restes {
    /// Images, copies de lecture et mesures, qui se refont.
    pub cache: u64,
    /// Les copies des montages.
    pub copies: u64,
    /// Ce qui permet d'annuler, et les versions d'avant des textes et des couvertures.
    pub versions: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Reste {
    Cache,
    Copies,
    /// Plus rien de ce qui a été fait jusque-là ne pourra être annulé.
    Versions,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MenageVu {
    /// null tant que rien n'a été cherché depuis l'ouverture de Régie.
    pub bilan: Option<BilanMenage>,
    pub restes: Restes,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RefusJeter {
    pub nom: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Jetes {
    /// Combien sont partis dans la corbeille de l'ordinateur.
    pub nombre: u32,
    pub octets: u64,
    pub refus: Vec<RefusJeter>,
}
