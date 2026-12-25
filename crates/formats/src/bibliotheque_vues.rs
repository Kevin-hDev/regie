//! Ce que les écrans reçoivent de la bibliothèque. Calculé à la demande, jamais écrit sur le disque.
use crate::{Element, Id, Licence, Mesures, Rayon};
use serde::Serialize;
use std::collections::BTreeSet;
use ts_rs::TS;

/// Ce qu'il faut savoir avant de se servir d'un élément. Régie dit ce que la licence notée exige, jamais « tu as le droit ».
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Alerte {
    /// Le fichier n'est plus dans l'atelier.
    FichierAbsent,
    LicenceACompleter,
    /// `le` : AAAA-MM-JJ.
    Expiree { le: String },
    /// Dans moins de `EXPIRATION_JOURS`.
    ExpireBientot { le: String, jours: u32 },
    /// Achat, abonnement ou accord écrit, sans aucun fichier pour le montrer.
    SansPreuve,
    /// L'attribution est exigée, et il manque l'auteur ou le lien pour l'écrire.
    CreditIncomplet,
    NonCommercial,
    /// Ne se diffuse pas modifié : une musique posée sous une voix l'est.
    ModificationInterdite,
    ContentId,
    ReclamationOuverte,
}

/// Une ligne de la bibliothèque.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ElementVu {
    pub id: Id,
    pub rayon: Rayon,
    pub titre: String,
    pub auteur: String,
    pub etiquettes: BTreeSet<String>,
    pub licence: Option<Licence>,
    pub mesures: Option<Mesures>,
    /// Adresse de média ; null si le fichier manque, ou si la fenêtre ne sait pas montrer ce format.
    pub adresse: Option<String>,
    /// Une image réduite, pour les listes ; null pour un son, ou tant qu'elle n'est pas prête.
    pub vignette: Option<String>,
    pub alertes: Vec<Alerte>,
    /// Dans combien de vidéos il sert.
    pub videos: u32,
    pub cree_le: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct VideoLiee {
    pub id: Id,
    pub titre: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ElementDetail {
    pub vu: ElementVu,
    pub element: Element,
    /// La phrase à recopier : celle de l'utilisateur, sinon celle que Régie prépare ; null si rien n'est à citer.
    pub credit: Option<String>,
    pub videos: Vec<VideoLiee>,
    /// Celles dont le fichier a disparu ou n'a plus la même empreinte.
    pub preuves_abimees: Vec<Id>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Refuse {
    pub nom: String,
    pub message: String,
}

/// Ce qu'a donné un dépôt dans la bibliothèque : un fichier refusé n'empêche pas les autres.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct AjoutElements {
    pub action: Option<Id>,
    pub ajoutes: Vec<Id>,
    /// Le même fichier y était : rien n'a été copié.
    pub deja_la: Vec<Id>,
    pub refuses: Vec<Refuse>,
}

/// Où en est la version finale par rapport aux réglages de la musique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EtatPose {
    Jamais,
    AJour,
    /// Les réglages, un morceau ou la vidéo de départ ont changé depuis.
    Depassee,
    /// Le fichier fabriqué n'est plus là, ou un autre programme l'a changé.
    Perdue,
}

/// La musique d'une vidéo, prête à être écoutée et créditée.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MusiqueVue {
    /// Ceux qui servent dans cette vidéo, chacun une fois.
    pub morceaux: Vec<ElementVu>,
    /// Ceux qui servent et ne sont plus dans la bibliothèque.
    pub retires: Vec<Id>,
    /// Les phrases d'attribution à recopier dans la légende.
    pub credits: Vec<String>,
    /// La vidéo sans musique, sur laquelle on pose ; null s'il n'y en a pas.
    pub depart: Option<String>,
    pub pose: EtatPose,
}
