use crate::{ControleNote, Etape, Fabrique, Id, Musique, Reseau, Retour, Sortie};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

pub const VERSION_FICHE: u32 = 1;

/// Le rôle d'un fichier dans sa vidéo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Role {
    Regarder,
    Finale,
    Couverture,
    Script,
    Legende,
}

/// De quoi retrouver un fichier renommé ou déplacé sans le lire en entier : sa taille, et l'empreinte de ses deux bouts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Repere {
    pub octets: u64,
    pub bouts: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Piece {
    /// Relatif à la source, séparé par des « / » sur tous les systèmes.
    pub chemin: String,
    pub repere: Repere,
    /// Désigné par l'utilisateur : ce choix n'est plus jamais redeviné.
    #[serde(default)]
    pub choisi: bool,
}

/// Tout ce que Régie sait d'une vidéo. `fiches/<id>.json` dans l'atelier, une seule autorité.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Fiche {
    pub version: u32,
    pub id: Id,
    /// Augmente à chaque écriture : c'est ce qui révèle qu'un autre ordinateur est passé par là.
    pub revision: u32,
    pub titre: String,
    pub source: Id,
    /// Relatif à la source ; vide si la vidéo est un fichier posé à sa racine.
    pub dossier: String,
    #[serde(default)]
    pub pieces: BTreeMap<Role, Piece>,
    /// Rôles que l'utilisateur a vidés exprès : jamais redevinés non plus.
    #[serde(default)]
    pub ecartes: BTreeSet<Role>,
    pub etape: Etape,
    #[serde(default)]
    pub retours: Vec<Retour>,
    #[serde(default)]
    pub musique: Musique,
    /// Les légendes propres à un réseau. Celle qui vaut pour tous les autres est le fichier désigné comme `legende`.
    #[serde(default)]
    pub legendes: BTreeMap<Reseau, String>,
    #[serde(default)]
    pub controle: ControleNote,
    /// Un constat, pas un choix : comme les repères, n'entre dans aucune comparaison et survit à une annulation.
    #[serde(default)]
    pub fabriques: BTreeMap<Role, Fabrique>,
    /// Les erreurs à ne plus refaire trouvées un jour dans cette vidéo, même corrigées depuis.
    #[serde(default)]
    pub lecons_vues: BTreeSet<Id>,
    /// Une au plus par réseau.
    #[serde(default)]
    pub sorties: BTreeMap<Reseau, Sortie>,
    /// L'idée dont elle vient, et l'accroche qui l'ouvre. Retirées, elles laissent ici un identifiant qui ne mène à rien.
    #[serde(default)]
    pub idee: Option<Id>,
    #[serde(default)]
    pub accroche: Option<Id>,
    /// L'empreinte de son montage quand l'utilisateur l'a retirée de « Montages » : retouché depuis, il y revient tout seul.
    #[serde(default)]
    pub hors_montages: Option<String>,
    pub creee_le: String,
    pub modifiee_le: String,
}
