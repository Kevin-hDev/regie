//! Le contrôle avant publication : ce qui se vérifie, ce qui est trouvé, et ce que l'utilisateur en a dit.
use crate::{Alerte, EtatFichier, Id, Reseau, Taille};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use ts_rs::TS;

/// Un point du contrôle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Sujet {
    /// Pour quel compte, et sur quels réseaux.
    Compte,
    Fichier,
    Format,
    Duree,
    Volume,
    /// Demandé seulement par une erreur à ne plus refaire : sans elle, un passage figé se signale, sans compter.
    Figes,
    Couverture,
    Legende,
    Musique,
    /// L'attribution qu'une licence exige, dans la légende.
    Credits,
    /// Vidéo verticale : rien d'utile sous les boutons des réseaux.
    Zones,
    Retours,
    /// Une erreur à ne plus refaire, à regarder.
    Lecon { lecon: Id },
}

impl Sujet {
    /// Une autre version de la vidéo remet le point en question.
    pub fn depend_de_la_video(&self) -> bool {
        matches!(self, Self::Format | Self::Duree | Self::Volume | Self::Figes | Self::Zones | Self::Lecon { .. })
    }

    /// Seul l'utilisateur peut dire si c'est bon.
    pub fn se_regarde(&self) -> bool {
        matches!(self, Self::Zones | Self::Lecon { .. })
    }

    /// Sans compte ou sans fichier, il n'y a rien à contrôler : cela ne s'écarte pas.
    pub fn s_ecarte(&self) -> bool {
        !matches!(self, Self::Compte | Self::Fichier)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Verdict {
    /// Regardé : rien à redire.
    Bon,
    /// Regardé : le défaut y est.
    Present,
    /// Laissé tel quel, exprès.
    Ecarte,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Decision {
    pub sujet: Sujet,
    pub verdict: Verdict,
    /// L'empreinte de ce qui était trouvé, et de la vidéo si le point en dépend. Autre chose à présent : le point se rouvre.
    pub pour: String,
    #[serde(default)]
    pub raison: Option<String>,
    pub le: String,
}

/// Un moment où l'image ne bouge pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct Passage {
    pub debut_s: f64,
    pub fin_s: f64,
}

/// La part du contrôle qui se garde dans la fiche d'une vidéo.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ControleNote {
    /// null : le seul compte de l'atelier, s'il n'y en a qu'un.
    #[serde(default)]
    pub compte: Option<Id>,
    /// Les réseaux du compte où cette vidéo ne sort pas.
    #[serde(default)]
    pub sans: BTreeSet<Reseau>,
    #[serde(default)]
    pub decisions: Vec<Decision>,
    /// Les passages figés que l'utilisateur a voulus.
    #[serde(default)]
    pub voulus: Vec<Passage>,
}

/// Ce qui empêche un point d'être bon. Les nombres sont arrondis à ce que la mesure vaut.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Constat {
    PasMesure,
    ARegarder,
    Present,

    /// L'atelier n'a pas encore de compte.
    SansCompte,
    /// Il en a plusieurs, et rien ne dit lequel.
    CompteAChoisir,
    SansReseau,
    FichierAbsent { etat: EtatFichier },

    AutreTaille { reseau: Reseau, largeur: u32, hauteur: u32, voulue: Taille },
    CodecImage { reseau: Reseau, codec: String },
    CodecSon { reseau: Reseau, codec: String },
    TropCourte { reseau: Reseau, duree_s: f64, min_s: f64 },
    TropLongue { reseau: Reseau, duree_s: f64, max_s: f64 },
    SansSon,
    Niveau { lufs: f64, voulu: f64, ecart: f64 },
    Crete { crete_db: f64, max_db: f64 },
    Fige { debut_s: f64, fin_s: f64 },

    SansCouverture,
    /// `voulue` : les proportions de la vidéo, ou un carré pour un son seul.
    FormeCouverture { largeur: u32, hauteur: u32, voulue: Taille },
    SansLegende { reseau: Reseau },
    LegendeLongue { reseau: Reseau, longueur: u32, max: u32 },

    MusiqueAChoisir,
    /// Jamais posée, ou plus à jour.
    MusiqueAPoser,
    /// « Déjà dans la vidéo », sans dire laquelle : sa licence n'est pas connue.
    MorceauxInconnus,
    /// Retiré de la bibliothèque : sa licence n'est plus connue.
    MorceauRetire { element: Id },
    Morceau { element: Id, titre: String, alerte: Alerte },
    SansCredit { reseau: Reseau, credit: String },

    RetoursOuverts { nombre: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EtatPoint {
    Bon,
    ARegler,
    PasVerifie,
    Ecarte,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PointControle {
    pub sujet: Sujet,
    pub etat: EtatPoint,
    /// Vide si le point est bon.
    pub constats: Vec<Constat>,
    /// Seulement tant qu'elle vaut.
    pub decision: Option<Decision>,
    /// Sur quoi porterait une décision prise maintenant. `None` : rien ne s'y décide encore.
    pub pour: Option<String>,
    /// Les erreurs à ne plus refaire que ce point vérifie.
    pub lecons: Vec<Id>,
}

/// Où en est la mesure de l'image et du son.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EtatAnalyse {
    /// Aucun fichier à mesurer pour le moment.
    SansObjet,
    EnCours,
    Faite,
    /// Arrêtée par l'utilisateur.
    AFaire,
    Ratee,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ReseauControle {
    pub reseau: Reseau,
    /// Les points qui l'empêchent d'y sortir, ceux de tous les réseaux compris.
    pub restent: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PassageVu {
    pub debut_s: f64,
    pub fin_s: f64,
    pub voulu: bool,
}

/// Une seule réponse : prête, ou ce qui manque.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Controle {
    pub compte: Option<Id>,
    pub reseaux: Vec<ReseauControle>,
    /// Les points ni bons, ni écartés. Zéro : la vidéo est prête.
    pub restent: u32,
    pub points: Vec<PointControle>,
    pub analyse: EtatAnalyse,
    /// À marquer sur la règle du temps : ceux que le seuil du compte retient.
    pub figes: Vec<PassageVu>,
}

/// Une image de la vidéo, à regarder sous les boutons des réseaux.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ImagePlanche {
    pub instant_s: f64,
    pub adresse: String,
}
