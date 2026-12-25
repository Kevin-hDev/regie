//! Le contrôle avant publication. `faits` lit, les familles jugent sans rien lire, et ce fichier en fait une seule réponse.
mod analyses;
mod decisions;
mod destination;
mod faits;
mod fichier;
mod image_et_son;
mod mesure;
mod musique;
mod ouvrir;
mod regards;
mod textes;

#[cfg(test)]
mod essais;

pub(crate) use analyses::Analyses;
pub(crate) use decisions::{juger, vouloir};
pub(crate) use faits::{commune, Commune, Regles};
pub(crate) use fichier::{absent, ouvrir as ouvrir_le_fichier};
pub(crate) use mesure::analyser;
pub(crate) use ouvrir::{ouvrir, planche, pret, Examen};

use crate::horloge::maintenant;
use crate::reperes::empreinte;
use destination::{viser, Cible};
use faits::Faits;
use regie_formats::{Constat, Controle, Decision, EtatFichier, EtatPoint, Id, Lecon, PointControle, Repere, Reseau, ReseauControle, Sujet, Taille, Verdict, Verification};
use std::collections::BTreeSet;

/// Un constat, et le réseau qu'il concerne. `None` : tous.
type Trouve = (Option<Reseau>, Constat);

/// L'erreur d'un calcul sur des nombres à virgule : une borne exacte reste dedans.
const A_PEINE: f64 = 1e-9;
const FORME_PRES: f64 = 0.01;

fn dixieme(nombre: f64) -> f64 {
    (nombre * 10.0).round() / 10.0
}

fn centieme(nombre: f64) -> f64 {
    (nombre * 100.0).round() / 100.0
}

fn memes_proportions((largeur, hauteur): (u32, u32), voulue: Taille) -> bool {
    let (a, b) = (f64::from(largeur) * f64::from(voulue.hauteur), f64::from(hauteur) * f64::from(voulue.largeur));
    (a - b).abs() <= FORME_PRES * b
}

struct Point {
    sujet: Sujet,
    trouves: Vec<Trouve>,
    lecons: Vec<Id>,
}

/// Ce que chaque point trouve, avant ce que l'utilisateur en a dit. Dans l'ordre de `Sujet`.
fn points(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<Point> {
    let la = faits.vu.fichier == EtatFichier::Present;
    let publiee = !cible.reseaux.is_empty();
    let compte = cible.compte.map(|c| &c.id);
    let lecons: Vec<&Lecon> = faits.regles.lecons.iter().filter(|l| !l.consigne.au_repos && (l.consigne.compte.is_none() || l.consigne.compte.as_ref() == compte)).collect();
    let qui = |verifie: fn(&Verification) -> bool| -> Vec<Id> { lecons.iter().filter(|l| verifie(&l.consigne.verification)).map(|l| l.id.clone()).collect() };
    let mut points = Vec::new();
    let mut lister = |sujet, trouves, lecons| points.push(Point { sujet, trouves, lecons });

    lister(Sujet::Compte, destination::compte(faits, cible), Vec::new());
    lister(Sujet::Fichier, destination::fichier(faits), Vec::new());
    if la && publiee {
        lister(Sujet::Format, destination::format(faits, cible), qui(|v| matches!(v, Verification::Format {})));
        lister(Sujet::Duree, destination::duree(faits, cible), qui(|v| matches!(v, Verification::Duree {})));
    }
    if la {
        lister(Sujet::Volume, image_et_son::volume(faits, cible), qui(|v| matches!(v, Verification::Volume {})));
        let des_s = lecons.iter().filter_map(|l| if let Verification::Fige { des_s } = l.consigne.verification { Some(des_s) } else { None }).reduce(f64::min);
        if let Some(des_s) = des_s {
            lister(Sujet::Figes, image_et_son::figes(faits, des_s), qui(|v| matches!(v, Verification::Fige { .. })));
        }
    }
    lister(Sujet::Couverture, image_et_son::couverture(faits), Vec::new());
    if publiee {
        lister(Sujet::Legende, textes::legende(faits, cible), Vec::new());
    }
    lister(Sujet::Musique, musique::musique(faits), Vec::new());
    let demandes = textes::demandes(faits);
    if publiee && !demandes.is_empty() {
        lister(Sujet::Credits, textes::credits(faits, cible, &demandes), Vec::new());
    }
    let zones = regards::zones(faits, cible);
    if la && !zones.is_empty() {
        lister(Sujet::Zones, zones, Vec::new());
    }
    lister(Sujet::Retours, regards::retours(faits), Vec::new());
    if la {
        for lecon in lecons.iter().filter(|l| matches!(l.consigne.verification, Verification::ARegarder {})) {
            lister(Sujet::Lecon { lecon: lecon.id.clone() }, vec![(None, Constat::ARegarder)], vec![lecon.id.clone()]);
        }
    }
    points
}

fn signer(constats: &[Constat], repere: Option<&Repere>, reseaux: &[Reseau], textes: &[&str]) -> Option<String> {
    serde_json::to_vec(&(constats, repere, reseaux, textes)).ok().map(|octets| empreinte(&octets))
}

/// Pour l'exemple : une de ses vidéos arrive déjà regardée, avant que rien soit mesuré. `reseaux` : pour les zones, ceux qui en couvrent. `textes` : pour une erreur, sa phrase.
pub(crate) fn regarde_d_avance(sujet: Sujet, verdict: Verdict, raison: Option<&str>, repere: &Repere, reseaux: &[Reseau], textes: &[&str]) -> Option<Decision> {
    let pour = signer(&[Constat::ARegarder], Some(repere), reseaux, textes)?;
    Some(Decision { sujet, verdict, pour, raison: raison.map(Into::into), le: maintenant() })
}

impl Point {
    /// Sans le réseau, un même constat peut revenir.
    fn constats(&self) -> Vec<Constat> {
        let mut constats: Vec<Constat> = Vec::new();
        for (_, constat) in &self.trouves {
            if !constats.contains(constat) {
                constats.push(constat.clone());
            }
        }
        constats
    }

    /// Ce sur quoi une décision se prend : autre chose de trouvé, une autre vidéo ou d'autres réseaux, et elle ne vaut plus.
    /// `None` : la vidéo n'est pas mesurée, ou ne se lit pas ; il n'y a encore rien à décider, et rien qui puisse la dire prête.
    fn empreinte(&self, faits: &Faits<'_>) -> Option<String> {
        let constats = self.constats();
        let repere = match self.sujet.depend_de_la_video() {
            true if constats.contains(&Constat::PasMesure) => return None,
            true => Some(faits.vu.repere.as_ref()?),
            false => None,
        };
        let reseaux: Vec<Reseau> = if self.sujet == Sujet::Zones { self.trouves.iter().filter_map(|t| t.0).collect() } else { Vec::new() };
        // « À regarder » et « un retour ouvert » se ressemblent tous : ces textes disent lequel.
        let textes: Vec<&str> = match &self.sujet {
            Sujet::Retours => regards::ouverts(faits.fiche).flat_map(|r| [r.id.as_str(), r.texte.as_str()]).collect(),
            Sujet::Lecon { lecon } => faits.regles.lecons.iter().filter(|l| l.id == *lecon).map(|l| l.consigne.phrase.as_str()).collect(),
            _ => Vec::new(),
        };
        signer(&constats, repere, &reseaux, &textes)
    }

    fn decision(&self, faits: &Faits<'_>) -> Option<Decision> {
        let pour = self.empreinte(faits)?;
        faits.fiche.controle.decisions.iter().find(|d| d.sujet == self.sujet && d.pour == pour && permis(&self.sujet, d.verdict)).cloned()
    }

    fn rendre(self, faits: &Faits<'_>) -> PointControle {
        let decision = self.decision(faits);
        let constats = match decision.as_ref().map(|d| d.verdict) {
            Some(Verdict::Bon) => Vec::new(),
            Some(Verdict::Present) => vec![Constat::Present],
            Some(Verdict::Ecarte) | None => self.constats(),
        };
        let etat = if constats.is_empty() {
            EtatPoint::Bon
        } else if decision.as_ref().is_some_and(|d| d.verdict == Verdict::Ecarte) {
            EtatPoint::Ecarte
        } else if constats.iter().all(|c| matches!(c, Constat::PasMesure | Constat::ARegarder)) {
            EtatPoint::PasVerifie
        } else {
            EtatPoint::ARegler
        };
        PointControle { pour: self.empreinte(faits), sujet: self.sujet, etat, constats, decision, lecons: self.lecons }
    }
}

/// Une fiche s'écrit aussi à la main : une décision qui n'a pas de sens pour ce point n'en est pas une.
fn permis(sujet: &Sujet, verdict: Verdict) -> bool {
    if verdict == Verdict::Ecarte { sujet.s_ecarte() } else { sujet.se_regarde() }
}

/// Les erreurs à ne plus refaire que la mesure retrouve ici. Chacune à son propre seuil : le point, lui, prend le plus exigeant.
fn revenues(faits: &Faits<'_>) -> Vec<Id> {
    let cible = viser(&faits.regles.comptes, &faits.fiche.controle);
    let rendus = points(faits, &cible).into_iter().map(|point| point.rendre(faits)).filter(|p| p.etat == EtatPoint::ARegler);
    let revenue = |id: &Id| match faits.regles.lecons.iter().find(|l| l.id == *id).map(|l| &l.consigne.verification) {
        Some(Verification::Fige { des_s }) => !image_et_son::figes(faits, *des_s).is_empty(),
        // Celle qui se regarde, c'est l'utilisateur qui la retrouve.
        Some(Verification::ARegarder {}) | None => false,
        Some(Verification::Volume {} | Verification::Duree {} | Verification::Format {}) => true,
    };
    rendus.flat_map(|p| p.lecons).filter(revenue).collect()
}

fn controler(faits: &Faits<'_>) -> Controle {
    let cible = viser(&faits.regles.comptes, &faits.fiche.controle);
    let mut reseaux: Vec<ReseauControle> = cible.reseaux.iter().map(|(reseau, _)| ReseauControle { reseau: *reseau, restent: 0 }).collect();
    let (mut restent, mut rendus) = (0, Vec::new());
    for point in points(faits, &cible) {
        let touches: BTreeSet<Option<Reseau>> = point.trouves.iter().map(|t| t.0).collect();
        let rendu = point.rendre(faits);
        if !matches!(rendu.etat, EtatPoint::Bon | EtatPoint::Ecarte) {
            restent += 1;
            reseaux.iter_mut().filter(|r| touches.contains(&None) || touches.contains(&Some(r.reseau))).for_each(|r| r.restent += 1);
        }
        rendus.push(rendu);
    }
    Controle { compte: cible.compte.map(|c| c.id.clone()), reseaux, restent, points: rendus, analyse: faits.vu.analyse, figes: image_et_son::a_marquer(faits, &cible) }
}
