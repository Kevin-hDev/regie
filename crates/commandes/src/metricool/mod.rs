//! Metricool, en lecture seule : ce qui est programmé, ce qui est en ligne et ses chiffres, reportés dans les fiches des vidéos.
mod autorisation;
mod chiffres;
mod cles;
mod copie;
mod lecture;
mod liens;
mod rangement;
mod rapprochement;
mod report;
mod retour;
mod serveur;
mod vue;

use regie_langues::dit;
use crate::coffre::Coffre;
use crate::erreurs::refus;
use crate::sources::relire_seule;
use crate::Regie;
use autorisation::{terminee, Demande};
use cles::Cles;
use rangement::ranger;
use regie_formats::{CodeErreur, CopieMetricool, Erreur, Evenement, GenreTravail, Id, MetricoolLu, MetricoolVu, VERSION_METRICOOL};
use retour::Retour;
use serveur::Serveur;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{MutexGuard, PoisonError};

/// Ouvre une page dans le navigateur de l'utilisateur, là où il est déjà connecté. false : il n'a pas voulu s'ouvrir.
pub type Navigateur = Box<dyn Fn(&str) -> bool + Send + Sync>;

pub(crate) fn sans_curl() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Il manque curl, le programme qui va lire Metricool. Installe-le, puis relance Régie."))
}

pub(crate) fn muet() -> Erreur {
    refus(CodeErreur::Occupe, dit!("Metricool ne répond pas. Vérifie ta connexion à internet, puis recommence."))
}

fn deconnecte() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Metricool n'est pas connecté."))
}

fn dans_l_exemple() -> Erreur {
    refus(CodeErreur::DemandeInvalide, dit!("Quitte l'exemple pour connecter ton Metricool."))
}

fn coffre(regie: &Regie) -> Result<&dyn Coffre, Erreur> {
    if regie.etat()?.reglages.exemple.is_some() {
        return Err(dans_l_exemple());
    }
    regie.coffre.as_deref().ok_or_else(sans_moyen)
}

fn sans_moyen() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Régie ne sait pas se connecter à Metricool sur cet ordinateur. Demande à ton IA de le lire et de tout noter ici."))
}

/// Une seule écriture de la copie à la fois. Pris avant l'état, qui reste libre pendant que les légendes se lisent.
fn seul(regie: &Regie) -> MutexGuard<'_, ()> {
    regie.metricool.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn voir(regie: &Regie) -> Result<MetricoolVu, Erreur> {
    let ici = regie.etat()?.reglages.exemple.is_none();
    let copie = if ici { copie::lire(regie)? } else { None };
    vue::composer(regie, ici && regie.coffre.is_some() && regie.navigateur.is_some(), copie.as_ref())
}

pub(crate) fn connecter(regie: &Regie) -> Result<MetricoolVu, Erreur> {
    let coffre = coffre(regie)?;
    let navigateur = regie.navigateur.as_deref().ok_or_else(sans_moyen)?;
    let cles = regie.travaux.sur_place(GenreTravail::ConnexionMetricool, |suivi| {
        let retour = Retour::ouvrir()?;
        let demande = Demande::preparer(regie, suivi.arret, retour.adresses())?;
        if !navigateur(&demande.adresse()) {
            return Err(refus(CodeErreur::ProgrammeAbsent, dit!("Ton navigateur ne s'est pas ouvert. Ouvre-le toi-même, puis recommence.")));
        }
        let code = retour.attendre(&demande.etat, suivi)?;
        demande.echanger(regie, suivi.arret, &code)
    })?;
    // Une lecture en route remettrait l'ancienne clé par-dessus celle-ci : elle finit d'abord.
    regie.travaux.sur_place(GenreTravail::Metricool, |_| {
        if let Err(panne) = cles.garder(coffre) {
            // À moitié rangée, elle ne sert à rien et ne reste pas derrière.
            Cles::oublier(coffre)?;
            return Err(panne);
        }
        let _seul = seul(regie);
        // Les anciennes publications restent : sans elles, la lecture qui suit écrirait par-dessus les dates corrigées par l'utilisateur.
        let neuve = || CopieMetricool { version: VERSION_METRICOOL, lu_le: None, publications: BTreeMap::new(), reliees: BTreeMap::new(), ecartees: BTreeSet::new() };
        copie::garder(regie, &CopieMetricool { lu_le: None, ..copie::lire(regie)?.unwrap_or_else(neuve) })
    })?;
    regie.annonces.dire(Evenement::Metricool);
    voir(regie)
}

pub(crate) fn oublier(regie: &Regie) -> Result<MetricoolVu, Erreur> {
    let coffre = coffre(regie)?;
    regie.travaux.arreter_genre(GenreTravail::Metricool);
    // À la suite de la lecture arrêtée : elle peut ranger une nouvelle clé jusqu'au bout.
    regie.travaux.sur_place(GenreTravail::Metricool, |_| {
        // La clé d'abord : coupée ici, Régie se dit encore connectée et l'utilisateur recommence.
        Cles::oublier(coffre)?;
        let _seul = seul(regie);
        copie::retirer(regie)
    })?;
    regie.annonces.dire(Evenement::Metricool);
    voir(regie)
}

pub(crate) fn lire(regie: &Regie) -> Result<MetricoolLu, Erreur> {
    let coffre = coffre(regie)?;
    copie::lire(regie)?.ok_or_else(deconnecte)?;
    regie.travaux.sur_place(GenreTravail::Metricool, |suivi| {
        let cles = Cles::lire(coffre)?.ok_or_else(terminee)?;
        let mut serveur = Serveur::ouvrir(regie, coffre, suivi, cles)?;
        let lues = lecture::tout(&mut serveur, suivi)?;
        // Une vidéo rangée ailleurs n'a plus son texte sous la main : elle ne serait pas reconnue.
        relire_seule(regie);
        // Après cette ligne, l'utilisateur ne peut plus renoncer : la lecture se reporte en entier.
        suivi.continuer()?;
        ranger(regie, Some(lues), BTreeMap::new())
    })
}

/// `choix` : la vidéo de chaque publication ; None, ce n'est pas une vidéo de Régie.
pub(crate) fn relier(regie: &Regie, choix: BTreeMap<String, Option<Id>>) -> Result<MetricoolLu, Erreur> {
    coffre(regie)?;
    ranger(regie, None, choix)
}

pub(crate) fn revoir(regie: &Regie) -> Result<MetricoolVu, Erreur> {
    coffre(regie)?;
    {
        let _seul = seul(regie);
        let copie = copie::lire(regie)?.ok_or_else(deconnecte)?;
        copie::garder(regie, &CopieMetricool { ecartees: BTreeSet::new(), ..copie })?;
    }
    regie.annonces.dire(Evenement::Metricool);
    voir(regie)
}
