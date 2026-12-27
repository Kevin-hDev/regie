//! Les habitudes de l'utilisateur : ce que `reglages.json` garde, et ce que l'ordinateur tient lui-même.
use crate::erreurs::refus;
use crate::reglages::ecrire_reglages;
use crate::{Ordinateur, Regie};
use regie_formats::{Autorisation, CodeErreur, Erreur, Evenement, OrdinateurVu, Preference, PreferencesVues, ReglagesOrdinateur};
use regie_langues::dit;

pub(crate) fn voir(regie: &Regie) -> Result<PreferencesVues, Erreur> {
    let preferences = regie.etat()?.reglages.preferences.clone();
    // Hors du verrou : l'ordinateur peut mettre du temps à répondre.
    let ordinateur = match &regie.ordinateur {
        Some(ordinateur) => Some(OrdinateurVu { au_demarrage: ordinateur.au_demarrage()?, notifications: ordinateur.notifications() }),
        None => None,
    };
    Ok(PreferencesVues { preferences, ordinateur })
}

pub(crate) fn changer(regie: &Regie, preference: Preference) -> Result<PreferencesVues, Erreur> {
    let prevenir = matches!(preference, Preference::NotifierQuestions(true) | Preference::NotifierTravaux(true) | Preference::NotifierSorties(true) | Preference::NotifierVersion(true));
    let (avant, apres) = {
        let mut etat = regie.etat()?;
        let avant = etat.reglages.preferences.clone();
        let mut preferences = avant.clone();
        preferences.poser(preference);
        let voulus = ReglagesOrdinateur { preferences: preferences.clone(), ..etat.reglages.clone() };
        ecrire_reglages(&regie.lieux.donnees, &voulus)?;
        etat.reglages = voulus;
        (avant, preferences)
    };
    if apres.cache_go != avant.cache_go {
        regie.medias.cache.borner(apres.cache_octets());
    }
    if prevenir {
        demander_une_fois(regie);
    }
    relu(regie)
}

/// Le choix de l'utilisateur est gardé même si la question ne peut pas se poser maintenant : elle le sera à la première notification.
fn demander_une_fois(regie: &Regie) {
    let Some(ordinateur) = regie.ordinateur.as_ref().filter(|o| o.notifications() == Autorisation::ADemander) else { return };
    if let Err(erreur) = ordinateur.demander_notifications() {
        eprintln!("autorisation de prévenir non demandée : {:?}", erreur.code);
    }
}

pub(crate) fn ouvrir_au_demarrage(regie: &Regie, oui: bool) -> Result<PreferencesVues, Erreur> {
    ordinateur(regie)?.changer_au_demarrage(oui)?;
    relu(regie)
}

pub(crate) fn demander_notifications(regie: &Regie) -> Result<PreferencesVues, Erreur> {
    ordinateur(regie)?.demander_notifications()?;
    relu(regie)
}

fn relu(regie: &Regie) -> Result<PreferencesVues, Erreur> {
    regie.annonces.dire(Evenement::Preferences);
    voir(regie)
}

fn ordinateur(regie: &Regie) -> Result<&dyn Ordinateur, Erreur> {
    regie.ordinateur.as_deref().ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Régie ne sait pas faire ça sur cet ordinateur.")))
}
