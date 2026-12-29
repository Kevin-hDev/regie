//! Inscrire une action annulable : la seule porte qui modifie les fiches, la bibliothèque, les idées et `atelier.json`.
mod annuler;
mod appliquer;
mod basculer;
mod dehors;
mod dossiers;
mod intention;
mod liste;
mod montages;
mod paroles;
mod places;
mod retrait;
mod revenir;
mod verifier;

pub(crate) use annuler::{annuler, lot_en_une_ligne, retablir};
pub(crate) use dossiers::{est_une_action, tout_oublier};
pub(crate) use intention::{en_suspens, est_une_intention, terminer};
pub(crate) use liste::liste;
pub(crate) use revenir::revenir_a;
pub(crate) use verifier::place_libre;

use crate::atelier::Atelier;
use crate::auteur::{auteur, lot, Lot};
use crate::chemins::{morceau, Sorte};
use crate::couvertures::Version;
use crate::erreurs::disque;
use crate::horloge::{age_ms, id_date, maintenant};
use crate::paroles::Geste;
use crate::reperes::empreinte;
use appliquer::{appliquer, Inscription};
use intention::{executer, Ecriture, Intention};
use regie_formats::bornes::HISTORIQUE_OCTETS;
use regie_formats::{Auteur, Automation, Element, Erreur, Fiche, FicheAtelier, Id, Idee, Montage, Paroles, Phrase, Piece, Question};
use serde::{Deserialize, Serialize};

pub(crate) const VERSION_ENTREE: u32 = 1;

/// Ce qu'une action veut changer dans l'atelier.
pub(crate) enum Changement {
    /// `None` : la fiche est retirée.
    Fiche(Id, Option<Box<Fiche>>),
    /// `None` : il sort de la bibliothèque.
    Element(Id, Option<Box<Element>>),
    /// `None` : elle est retirée.
    Idee(Id, Option<Box<Idee>>),
    /// `None` : elle est retirée.
    Question(Id, Option<Box<Question>>),
    Automation(Id, Option<Box<Automation>>),
    Atelier(Box<FicheAtelier>),
    Paroles(Id, Geste),
    /// `None` : la vidéo n'a plus de montage.
    Montage(Id, Option<Box<Montage>>),
}

/// De quoi défaire : l'état d'avant, et l'empreinte de l'état d'après.
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum Defaire {
    Fiche { id: Id, avant: Option<Box<Fiche>>, apres: Option<String> },
    Element { id: Id, avant: Option<Box<Element>>, apres: Option<String> },
    Idee { id: Id, avant: Option<Box<Idee>>, apres: Option<String> },
    Question { id: Id, avant: Option<Box<Question>>, apres: Option<String> },
    Automation { id: Id, avant: Option<Box<Automation>>, apres: Option<String> },
    Atelier { avant: Box<FicheAtelier>, apres: String },
    /// Un texte de l'utilisateur ; `version` garde ses octets d'avant.
    Texte {
        video: Id,
        chemin: String,
        version: Id,
        apres: String,
        /// Son empreinte d'avant, puis celle d'avant la dernière écriture regroupée. L'entrée se note avant le texte : ratée ou
        /// coupée, l'écriture le laisse dans l'un de ces états, et l'action reste annulable.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        avant: Vec<String>,
    },
    /// Un texte vide que Régie vient de créer.
    Cree { video: Id, chemin: String, apres: String },
    /// L'inverse : un texte vide que Régie vient d'effacer.
    Efface { video: Id, chemin: String },
    /// La couverture que Régie fabrique ; `None` : il n'y avait pas de fichier.
    Couverture {
        video: Id,
        chemin: String,
        avant: Option<Version>,
        apres: Option<Version>,
        /// Celle que Régie avait reconnue dans le dossier, et dont la fabriquée a pris la place.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        devinee: Option<Piece>,
    },
    /// Une écoute : elles changent toutes. `None` : jamais écoutée.
    Paroles { video: Id, avant: Option<Box<Paroles>>, apres: Option<String> },
    /// Une correction. `apres` absente : la phrase s'en est allée ; `rang` : la place où la remettre.
    Phrase {
        video: Id,
        /// Son écoute : réécoutée depuis, la vidéo n'a plus de place pour elle.
        #[serde(default)]
        ecoutee_le: String,
        rang: usize,
        avant: Option<Phrase>,
        apres: Option<Phrase>,
    },
    /// `None` : la vidéo n'avait pas de montage, ou n'en a plus.
    Montage { video: Id, avant: Option<Box<Montage>>, apres: Option<String> },
}

impl Defaire {
    /// La seule vidéo que ce morceau concerne. Son arrivée et son retrait sont l'affaire de l'atelier : ce ne sont pas des moments où elle revient.
    fn video(&self) -> Option<&Id> {
        match self {
            Self::Fiche { avant: None, .. } | Self::Fiche { apres: None, .. } => None,
            Self::Fiche { id: video, .. } | Self::Texte { video, .. } | Self::Cree { video, .. } | Self::Efface { video, .. } | Self::Couverture { video, .. } | Self::Paroles { video, .. } | Self::Phrase { video, .. } | Self::Montage { video, .. } => Some(video),
            Self::Element { .. } | Self::Idee { .. } | Self::Question { .. } | Self::Automation { .. } | Self::Atelier { .. } => None,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Entree {
    pub version: u32,
    pub id: Id,
    pub le: String,
    pub quoi: String,
    pub video: Option<Id>,
    #[serde(default)]
    pub par: Auteur,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot: Option<Lot>,
    /// Quand elle a été annulée, tant qu'elle l'est.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annulee: Option<Id>,
    /// Qui l'a annulée. Rien : une version de Régie qui ne le notait pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annulee_par: Option<Auteur>,
    /// Une IA a retiré quelque chose, et l'état d'avant n'est plus qu'ici : les autres actions d'une IA ne la font pas oublier.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retire: bool,
    /// Toujours en dernier : le reste se lit sans lui (`dossiers::tete`), et il peut peser des centaines de Mo.
    pub defaire: Vec<Defaire>,
}

impl Entree {
    pub(crate) fn nouvelle(quoi: impl Into<String>, video: Option<Id>, defaire: Vec<Defaire>) -> Self {
        Self { version: VERSION_ENTREE, id: id_date(), le: maintenant(), quoi: quoi.into(), video, par: auteur(), lot: lot(), annulee: None, annulee_par: None, retire: false, defaire }
    }
}

fn json<T: Serialize>(valeur: &T) -> Result<String, Erreur> {
    serde_json::to_string_pretty(valeur).map_err(|e| disque(e.into()))
}

pub(crate) fn trace_atelier(fiche: &FicheAtelier) -> Result<String, Erreur> {
    json(&FicheAtelier { revision: 0, ..fiche.clone() }).map(|t| empreinte(t.as_bytes()))
}

/// Une action annulable. Rend son identifiant, ou rien si elle n'a rien changé que l'utilisateur ait décidé :
/// l'annuler ne ferait rien de visible.
pub(crate) fn inscrire(atelier: &mut Atelier, entree: Entree, changements: Vec<Changement>) -> Result<Option<Id>, Erreur> {
    appliquer(atelier, changements, Inscription::Nouvelle(entree))
}

/// La suite d'une action qui n'a changé qu'une fiche : elle garde l'état d'avant. Rien, et l'action s'oublie, si la fiche y est revenue.
pub(crate) fn prolonger(atelier: &mut Atelier, entree: Entree, changements: Vec<Changement>) -> Result<Option<Id>, Erreur> {
    appliquer(atelier, changements, Inscription::Suite(entree))
}

/// Un repère relu n'est pas un geste de l'utilisateur : écrit par la même porte, sans rien à annuler.
pub(crate) fn noter_reperes(atelier: &mut Atelier, changements: Vec<Changement>) -> Result<(), Erreur> {
    appliquer(atelier, changements, Inscription::Aucune).map(drop)
}

/// Des frappes d'affilée ne font qu'une action, tant que la première n'a pas cet âge.
const REGROUPEES_MS: u64 = 60_000;

/// La dernière action, si la suivante peut la prolonger : de la même main, il y a moins d'une minute, ni annulée, ni suivie
/// d'annulées qu'une nouvelle action oublierait, ni d'un autre lot, dont l'annulation emporterait la suite.
pub(crate) fn derniere(atelier: &Atelier) -> Result<Option<Entree>, Erreur> {
    let mut datees = dossiers::lieux(&atelier.racine, None)?.into_iter().filter_map(|lieu| Some((age_ms(&lieu.id)?, lieu)));
    let Some((_, lieu)) = datees.next().filter(|(age, _)| *age < REGROUPEES_MS) else { return Ok(None) };
    if !dossiers::annulees(&atelier.racine, lieu.video.as_ref())?.is_empty() {
        return Ok(None);
    }
    Ok(liste::entree(&atelier.racine, &lieu).filter(|e| e.lot == lot() && e.par == auteur()))
}

/// La dernière action d'une IA qui répond à `voulue` : de quoi l'annoncer, et l'annuler.
pub(crate) fn derniere_d_une_ia(atelier: &Atelier, voulue: impl Fn(&Entree) -> bool) -> Result<Option<Entree>, Erreur> {
    // Datée du futur, ou sans date, aucune ne vient d'être faite.
    let les_siennes = dossiers::lieux(&atelier.racine, None)?.into_iter().filter(|lieu| age_ms(&lieu.id).is_some() && dossiers::de_l_ia(&atelier.racine, lieu));
    let trouvee = liste::entrees(&atelier.racine, les_siennes, HISTORIQUE_OCTETS).map(|(_, e)| e).find(voulue);
    Ok(trouvee)
}

/// Ce qu'une IA a refait de ce texte ou de cette couverture (`touche`) depuis que l'utilisateur y a touché, `max` au plus ; la
/// dernière d'abord.
pub(crate) fn recritures_d_une_ia(atelier: &Atelier, video: &Id, max: usize, touche: impl Fn(&Defaire) -> bool) -> Result<Vec<Entree>, Erreur> {
    let lieux = dossiers::lieux(&atelier.racine, Some(video))?.into_iter();
    let recritures = liste::entrees(&atelier.racine, lieux, HISTORIQUE_OCTETS).map(|(_, e)| e).filter(|e| e.annulee.is_none() && e.defaire.iter().any(&touche));
    Ok(recritures.take_while(|e| e.par == Auteur::Ia).take(max).collect())
}

/// Deux actions qui se suivent n'en font plus qu'une, à la place de la première. `defaire` vide : ensemble, elles n'ont rien changé.
/// D'un seul bloc : coupé au milieu, ni l'une ni l'autre ne s'annulerait plus.
pub(crate) fn fondre(atelier: &Atelier, premiere: Entree, seconde: &Entree, defaire: Vec<Defaire>) -> Result<(), Erreur> {
    let lieux = [&premiere, seconde].map(dossiers::Lieu::de);
    let fondue = if defaire.is_empty() { None } else { Some(json(&Entree { le: seconde.le.clone(), defaire, ..premiere })?) };
    executer(atelier, Intention::new(vec![Ecriture::d_historique(&lieux[0], fondue), Ecriture::d_historique(&lieux[1], None)], Vec::new()))
}

pub(crate) fn reecrire(atelier: &Atelier, entree: &Entree) -> Result<(), Erreur> {
    let lieu = dossiers::Lieu::de(entree);
    crate::ecriture::ecrire(&morceau(&atelier.racine, &lieu.chemin(), Sorte::Fichier)?, json(entree)?.as_bytes()).map_err(disque)
}

/// Une action qui n'a plus rien à défaire.
pub(crate) fn oublier(atelier: &Atelier, entree: &Entree) -> Result<(), Erreur> {
    crate::ecriture::effacer(&morceau(&atelier.racine, &dossiers::Lieu::de(entree).chemin(), Sorte::Fichier)?).map_err(disque)
}
