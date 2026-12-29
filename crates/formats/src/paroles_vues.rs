//! Les paroles telles que les écrans les montrent, et de quoi écouter sur cet ordinateur.
use crate::{EtatFichier, Langue, Phrase};
use serde::Serialize;
use ts_rs::TS;

/// Ce qui empêche d'écouter une vidéo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum SansEcoute {
    FichierAbsent { etat: EtatFichier },
    SansSon,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ParolesVues {
    /// null : rien n'empêche d'écouter cette vidéo.
    pub empeche: Option<SansEcoute>,
    /// null : jamais écoutée.
    pub ecoute: Option<EcouteVue>,
    /// Les sous-titres du montage, en temps du montage : c'est là qu'ils se corrigent. Un passage montré deux fois y est deux fois,
    /// sous le même identifiant. null : pas de montage, ou sans sous-titres.
    pub du_montage: Option<Vec<Phrase>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct EcouteVue {
    /// Vide : personne n'y parle.
    pub phrases: Vec<Phrase>,
    pub langue: Option<Langue>,
    pub ecoutees_le: String,
    /// La vidéo a changé depuis : les instants peuvent être décalés.
    pub d_avant: bool,
}

/// De quoi écouter des paroles sur cet ordinateur. Rien ne part ailleurs.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OutilEcoute {
    /// Le programme qui écoute est installé.
    pub programme: bool,
    /// Faux : cet ordinateur n'a pas de quoi télécharger ; le modèle se choisit parmi ses fichiers.
    pub telechargeable: bool,
    pub modele: ModeleEcoute,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ModeleEcoute {
    /// Le nom de son fichier.
    pub nom: String,
    pub octets: u64,
    /// La page d'où il vient.
    pub source: String,
    pub licence: String,
    pub etat: EtatModele,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum EtatModele {
    Absent,
    /// Un téléchargement arrêté en route, à reprendre d'ici.
    Commence { octets: u64 },
    /// Complet, et son empreinte est la bonne.
    Pret,
}
