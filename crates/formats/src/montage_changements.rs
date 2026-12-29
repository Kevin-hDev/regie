//! Ce qu'on demande à un montage.
use crate::{Dessus, FormatMontage, Id, Partie, Phrase, Plan, Rayon, StyleSousTitres};
use serde::Deserialize;
use ts_rs::TS;

/// Un geste de l'utilisateur en fait un ou plusieurs, dans l'ordre : tous, ou aucun.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[serde(tag = "quoi", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum ChangementMontage {
    /// Même identifiant : remplace, et déplace si `rang` change. `rang` : sa place dans la liste finale ; absent, il garde la
    /// sienne, ou va à la fin.
    PoserPlan { plan: Plan, rang: Option<u32> },
    RetirerPlan { id: Id },
    /// `a_s` : instant du montage. La seconde moitié porte `neuf`.
    CouperPlan { id: Id, a_s: f64, neuf: Id },
    PoserPiste { id: Id, sorte: Rayon, coupee: bool },
    /// Même identifiant : remplace, et change de piste au besoin.
    PoserSon { piste: Id, son: Partie },
    RetirerSon { id: Id },
    /// Refusé tant qu'un plan, un son ou une image par-dessus s'en sert.
    RetirerMedia { id: Id },
    /// Même identifiant : remplace. `rang` : sa place dans l'ordre du dessin ; absent, il garde la sienne, ou passe devant.
    PoserDessus { dessus: Dessus, rang: Option<u32> },
    RetirerDessus { id: Id },
    StyleSousTitres { style: StyleSousTitres, hauteur: f64, mot_par_mot: bool },
    /// Toutes celles d'un média, à la place des siennes. Vide : il n'en a plus.
    PoserPhrases { media: Id, phrases: Vec<Phrase> },
    /// Même identifiant : remplace.
    PoserPhrase { media: Id, phrase: Phrase },
    RetirerPhrase { media: Id, id: Id },
    Format { format: FormatMontage },
    PlansMuets { muets: bool },
}

/// Ce que l'utilisateur vient de faire : le nom de l'action dans l'historique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GesteMontage {
    Ajouter,
    Retirer,
    Deplacer,
    Raccourcir,
    Couper,
    Dupliquer,
    Remplacer,
    Cadrer,
    Volume,
    Fondu,
    Vitesse,
    Hauteur,
    BaisserSousLaVoix,
    Silence,
    Detacher,
    Format,
    Piste,
    Texte,
    SousTitres,
    Transition,
    Mouvement,
    Couleurs,
}
