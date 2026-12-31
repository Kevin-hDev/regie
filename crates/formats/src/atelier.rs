use crate::{Compte, Id, Lecon, ListeEtapes};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// La plus récente que Régie sait lire. Un atelier sans dossier de sons s'écrit encore en 1 : la version 1.0.0 l'ouvre.
pub const VERSION_ATELIER: u32 = 2;

/// Comment lire une source : chaque sous-dossier est une vidéo, ou chaque fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Decoupe {
    Dossier,
    Fichier,
}

/// Ce que l'utilisateur fait de ce qu'il y a dans une source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum UsageSource {
    /// Des vidéos à finir et à publier.
    #[default]
    Videos,
    /// Des sons dont il se sert dans ses vidéos : aucun ne devient une vidéo.
    Sons,
}

/// Un dossier de vidéos ou de sons de l'utilisateur. Son emplacement dépend de l'ordinateur : il est dans `ReglagesOrdinateur`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Source {
    pub id: Id,
    pub nom: String,
    pub decoupe: Decoupe,
    /// Tu pour des vidéos : écrit, il changerait l'empreinte des fiches que la version 1.0.0 a notées dans l'historique.
    #[serde(default, skip_serializing_if = "de_videos")]
    #[ts(as = "Option<UsageSource>", optional)]
    pub usage: UsageSource,
    /// Sous-dossiers ou fichiers dont l'utilisateur a retiré la vidéo : la relecture ne les ramène pas.
    #[serde(default)]
    pub ignores: Vec<String>,
    /// Des sons, ou des sous-dossiers entiers, relatifs au dossier, que l'utilisateur a retirés de la liste des sons trouvés. Leur fichier ne bouge pas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub sons_retires: Vec<String>,
}

fn de_videos(usage: &UsageSource) -> bool {
    *usage == UsageSource::Videos
}

impl Source {
    pub fn de_sons(&self) -> bool {
        self.usage == UsageSource::Sons
    }
}

/// `atelier.json`, à la racine du dossier de Régie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FicheAtelier {
    pub version: u32,
    pub id: Id,
    pub revision: u32,
    pub listes: Vec<ListeEtapes>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub comptes: Vec<Compte>,
    #[serde(default)]
    pub lecons: Vec<Lecon>,
    /// Leur fichier reste dans le dossier des polices. Vide, la liste ne s'écrit pas : l'historique de la 1.0.0 a noté l'empreinte d'une fiche sans elle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub polices_retirees: Vec<Id>,
    pub cree_le: String,
}

impl FicheAtelier {
    /// Celle à écrire : la version 1.0.0 ferait une vidéo de chaque son d'un dossier de sons. Devant une version 2, elle ne note plus rien.
    pub fn version_voulue(&self) -> u32 {
        if self.sources.iter().any(Source::de_sons) { 2 } else { 1 }
    }
}

/// Une police que l'utilisateur a ajoutée. La page la lit à `adresse`, puis la nomme par sa clé dans les textes d'un montage.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PoliceVue {
    pub cle: Id,
    pub nom: String,
    pub adresse: String,
}
