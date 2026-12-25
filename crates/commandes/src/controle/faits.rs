//! Ce que le contrôle a besoin de savoir d'une vidéo, lu avant de juger. Rien ne se lit en tenant l'état : les règles s'y copient d'abord.
use super::Examen;
use crate::atelier::Atelier;
use crate::bibliotheque::{alertes, aujourd_hui, credit, fichier, present};
use crate::chemins::{lire_borne, resoudre_dans};
use crate::couverture::taille;
use crate::medias::Analyse;
use crate::sources::dans_le_nuage;
use crate::textes::codage::decoder;
use regie_formats::{Alerte, ChoixMusique, Compte, Element, EtatAnalyse, EtatFichier, EtatPose, Fiche, Id, Lecon, Mesures, Repere, Role};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Douze fois la plus longue légende qu'un réseau accepte : au-delà, ce n'en est pas une.
const LEGENDE_OCTETS: u64 = 64 * 1024;

/// Ce qui vaut pour tout l'atelier, copié sous le verrou.
pub(crate) struct Regles {
    pub(super) comptes: Vec<Compte>,
    pub(super) lecons: Vec<Lecon>,
    /// Seulement les morceaux dont ces vidéos se servent.
    pub(super) elements: BTreeMap<Id, Element>,
    pub(super) racine: PathBuf,
}

impl Regles {
    pub(crate) fn de<'f>(atelier: &Atelier, fiches: impl IntoIterator<Item = &'f Fiche>) -> Self {
        let ids = fiches.into_iter().flat_map(|f| f.musique.elements());
        let elements = ids.filter_map(|id| Some((id.clone(), atelier.elements.par_id.get(id)?.clone()))).collect();
        Self { comptes: atelier.fiche.comptes.clone(), lecons: atelier.fiche.lecons.clone(), elements, racine: atelier.racine.clone() }
    }
}

/// Ce que la mesure dit du fichier choisi.
pub(super) struct Vu {
    pub fichier: EtatFichier,
    pub analyse: EtatAnalyse,
    /// Lues par FFprobe bien avant la fin de l'analyse.
    pub mesures: Option<Mesures>,
    pub faite: Option<Arc<Analyse>>,
    /// Lu sur le disque, pas dans la fiche : elle ne le relit qu'avec tout le dossier.
    pub repere: Option<Repere>,
}

impl Vu {
    pub(super) fn sans(fichier: EtatFichier) -> Self {
        Self { fichier, analyse: EtatAnalyse::SansObjet, mesures: None, faite: None, repere: None }
    }

    pub(super) fn mesure(faite: Arc<Analyse>) -> Self {
        Self { fichier: EtatFichier::Present, analyse: EtatAnalyse::Faite, mesures: Some(faite.mesures.clone()), repere: Some(faite.repere.clone()), faite: Some(faite) }
    }
}

pub(super) enum Couverture {
    Absente,
    /// Là, mais Régie ne sait pas en lire la taille.
    Illisible,
    Taille(u32, u32),
}

pub(crate) enum Commune {
    Absente,
    Illisible,
    Texte(String),
}

pub(super) struct Morceau {
    pub titre: String,
    pub alertes: Vec<Alerte>,
    pub credit: Option<String>,
}

pub(super) struct Faits<'a> {
    pub fiche: &'a Fiche,
    pub regles: &'a Regles,
    pub pose: EtatPose,
    pub vu: Vu,
    pub couverture: Couverture,
    pub commune: Commune,
    /// `None` : la bibliothèque ne l'a plus.
    pub morceaux: Vec<(&'a Id, Option<Morceau>)>,
}

impl<'a> Faits<'a> {
    pub(super) fn lire(Examen { regles, fiche, racine, pose }: Examen<'a>, vu: Vu) -> Self {
        let ce_jour = aujourd_hui();
        let morceau = |element: &Element| {
            // Une fois dans la vidéo, le fichier du morceau ne sert plus.
            let la = !a_poser(fiche, pose) || present(fichier(&regles.racine, element), element.octets).is_some();
            Morceau { titre: element.titre.clone(), alertes: alertes(element, la, ce_jour), credit: credit(element, true) }
        };
        let morceaux = fiche.musique.elements().into_iter().map(|id| (id, regles.elements.get(id).map(morceau))).collect();
        Self { fiche, regles, pose, vu, couverture: couverture(fiche, racine), commune: commune(fiche, racine), morceaux }
    }

    /// Le son de la vidéo va encore changer.
    pub(super) fn a_poser(&self) -> bool {
        a_poser(self.fiche, self.pose)
    }
}

fn a_poser(fiche: &Fiche, pose: EtatPose) -> bool {
    fiche.musique.choix == ChoixMusique::Ici && pose != EtatPose::AJour
}

enum Lieu {
    Absent,
    /// Dossier débranché, ou fichier resté en ligne : le lire le téléchargerait.
    Hors,
    La(PathBuf),
}

fn lieu(fiche: &Fiche, racine: Option<&Path>, role: Role) -> Lieu {
    let Some(piece) = fiche.pieces.get(&role) else { return Lieu::Absent };
    let Some(racine) = racine else { return Lieu::Hors };
    let trouve = resoudre_dans(racine, &piece.chemin).ok().and_then(|chemin| Some((chemin.metadata().ok().filter(|m| m.is_file())?, chemin)));
    match trouve {
        None => Lieu::Absent,
        Some((infos, _)) if dans_le_nuage(&infos) => Lieu::Hors,
        Some((_, chemin)) => Lieu::La(chemin),
    }
}

fn couverture(fiche: &Fiche, racine: Option<&Path>) -> Couverture {
    match lieu(fiche, racine, Role::Couverture) {
        Lieu::Absent => Couverture::Absente,
        Lieu::Hors => Couverture::Illisible,
        Lieu::La(chemin) => taille(&chemin).map_or(Couverture::Illisible, |(largeur, hauteur)| Couverture::Taille(largeur, hauteur)),
    }
}

pub(crate) fn commune(fiche: &Fiche, racine: Option<&Path>) -> Commune {
    match lieu(fiche, racine, Role::Legende) {
        Lieu::Absent => Commune::Absente,
        Lieu::Hors => Commune::Illisible,
        Lieu::La(chemin) => match lire_borne(&chemin, LEGENDE_OCTETS).map(|octets| decoder(&octets).contenu) {
            Err(_) => Commune::Illisible,
            Ok(texte) if texte.trim().is_empty() => Commune::Absente,
            Ok(texte) => Commune::Texte(texte),
        },
    }
}
