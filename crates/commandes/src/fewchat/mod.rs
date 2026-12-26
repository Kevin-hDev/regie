//! Fewchat connecté : Régie lit ses automations et n'y change rien. Elle ne fait que des demandes de lecture.
mod demande;
mod messages;
mod page;

use crate::automations::lister;
use crate::chemins::lire_borne;
use crate::coffre::Coffre;
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{disque, refus};
use crate::horloge::{maintenant, nouvel_id};
use crate::journal::Ligne;
use crate::travaux::Suivi;
use crate::Regie;
use demande::Acces;
use regie_formats::bornes::{AUTOMATIONS_MAX, AUTOMATIONS_OCTETS};
use regie_formats::{AutomationLue, AutomationsVues, CodeErreur, CopieFewchat, Erreur, Evenement, FewchatVu, GenreTravail, Secret, VERSION_FEWCHAT};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const NOM: &str = "fewchat.json";
const EN_TOUT: Duration = Duration::from_secs(10 * 60);
/// Les dossiers à ouvrir pour trouver une première automation.
const DOSSIERS_MAX: usize = 20;
const TROUSSEAU: &str = "L'ordinateur n'a pas voulu ouvrir son trousseau de mots de passe. Recommence, et accepte s'il te le demande.";

pub(crate) fn voir(regie: &Regie) -> Result<AutomationsVues, Erreur> {
    let mut etat = regie.etat()?;
    // L'exemple ne montre rien de l'utilisateur.
    let ici = etat.reglages.exemple.is_none();
    let copie = if ici { lire_copie(regie)? } else { None };
    let liste = lister(etat.atelier(&regie.lieux.donnees)?, copie.as_ref());
    let (adresse, lu_le) = copie.map(|c| (c.adresse, c.lu_le)).unzip();
    Ok(AutomationsVues { liste, fewchat: FewchatVu { possible: ici && regie.coffre.is_some(), adresse, lu_le } })
}

pub(crate) fn connecter(regie: &Regie, adresse: &str, secret: &Secret) -> Result<AutomationsVues, Erreur> {
    let coffre = coffre(regie)?;
    let adresse = demande::origine(adresse)?;
    let copie = regie.travaux.sur_place(GenreTravail::Automations, |suivi| lire(regie, adresse, secret.lire(), suivi))?;
    let meme_adresse = {
        let _etat = regie.etat()?;
        let meme = lire_copie(regie)?.is_some_and(|c| c.adresse == copie.adresse);
        if !meme {
            // L'ancienne d'abord : coupée après, Régie enverrait le nouveau mot de passe à l'ancienne adresse.
            effacer(&chemin(regie)).map_err(disque)?;
        }
        meme
    };
    // Hors du verrou de l'état : le trousseau peut attendre une réponse de l'utilisateur.
    coffre.garder(secret.lire()).map_err(|_| refus(CodeErreur::Interne, TROUSSEAU))?;
    let ecrite = regie.etat().and_then(|_etat| ecrire_copie(regie, &copie));
    if let Err(panne) = ecrite {
        if !meme_adresse {
            // Pas connectée : le mot de passe ne reste pas derrière.
            coffre.oublier().map_err(|_| refus(CodeErreur::Interne, TROUSSEAU))?;
        }
        return Err(panne);
    }
    regie.annonces.dire(Evenement::Automations);
    voir(regie)
}

pub(crate) fn relire(regie: &Regie) -> Result<AutomationsVues, Erreur> {
    let coffre = coffre(regie)?;
    let deconnecte = || refus(CodeErreur::Introuvable, "Fewchat n'est pas connecté.");
    let adresse = lire_copie(regie)?.ok_or_else(deconnecte)?.adresse;
    let secret = coffre.lire().map_err(|_| refus(CodeErreur::Interne, TROUSSEAU))?;
    let secret = secret.ok_or_else(|| refus(CodeErreur::Introuvable, "Le mot de passe de Fewchat n'est plus dans ton ordinateur. Connecte Fewchat à nouveau."))?;
    let copie = regie.travaux.sur_place(GenreTravail::Automations, |suivi| lire(regie, adresse, &secret, suivi))?;
    {
        let _etat = regie.etat()?;
        // Déconnecté ou connecté ailleurs pendant la lecture : elle ne revient pas dessus.
        if lire_copie(regie)?.is_none_or(|c| c.adresse != copie.adresse) {
            return Err(deconnecte());
        }
        ecrire_copie(regie, &copie)?;
    }
    regie.annonces.dire(Evenement::Automations);
    voir(regie)
}

pub(crate) fn oublier(regie: &Regie) -> Result<AutomationsVues, Erreur> {
    let coffre = coffre(regie)?;
    // Une lecture en route se servirait encore du mot de passe oublié.
    regie.travaux.arreter_genre(GenreTravail::Automations);
    // Le mot de passe d'abord : coupée ici, Régie se dit encore connectée et l'utilisateur recommence.
    coffre.oublier().map_err(|_| refus(CodeErreur::Interne, TROUSSEAU))?;
    {
        let _etat = regie.etat()?;
        effacer(&chemin(regie)).map_err(disque)?;
    }
    regie.annonces.dire(Evenement::Automations);
    voir(regie)
}

fn coffre(regie: &Regie) -> Result<&dyn Coffre, Erreur> {
    if regie.etat()?.reglages.exemple.is_some() {
        return Err(refus(CodeErreur::DemandeInvalide, "Quitte l'exemple pour connecter ton Fewchat."));
    }
    regie.coffre.as_deref().ok_or_else(|| refus(CodeErreur::ProgrammeAbsent, "Régie ne sait pas garder un mot de passe sur cet ordinateur. Demande à ton IA de noter tes automations."))
}

/// Une page par automation, l'une après l'autre.
// ponytail: une demande à la fois, une demi-seconde par automation ; les regrouper dans un seul curl si quelqu'un en a des centaines.
fn lire(regie: &Regie, adresse: String, secret: &str, suivi: &Suivi<'_>) -> Result<CopieFewchat, Erreur> {
    let depart = Instant::now();
    let acces = Acces { regie, adresse: &adresse, secret, arret: suivi.arret };
    let premiere = premiere(&acces)?;
    let mut restantes: BTreeSet<u64> = premiere.into_iter().collect();
    let (mut vues, mut automations) = (BTreeSet::new(), Vec::new());
    while let Some(numero) = restantes.pop_first() {
        if depart.elapsed() > EN_TOUT {
            return Err(refus(CodeErreur::Occupe, "Fewchat répond trop lentement, Régie a arrêté. Recommence plus tard."));
        }
        vues.insert(numero);
        // Partie depuis que la liste a été lue.
        let Some(html) = acces.page(&format!("/admin/flows/{numero}"))? else { continue };
        let lue = page::automation(&html).ok_or_else(demande::pas_fewchat)?;
        restantes.extend(lue.toutes.iter().filter(|n| !vues.contains(*n)).take(AUTOMATIONS_MAX.saturating_sub(vues.len())));
        automations.push(AutomationLue { numero, contenu: lue.contenu });
        suivi.avancer(vues.len() as f64 / (vues.len() + restantes.len()) as f64);
    }
    if premiere.is_some() && automations.is_empty() {
        return Err(refus(CodeErreur::Occupe, "Fewchat a changé pendant la lecture. Recommence."));
    }
    Ok(CopieFewchat { version: VERSION_FEWCHAT, adresse, lu_le: maintenant(), automations })
}

/// La page d'une automation nomme toutes les autres : une seule suffit. La liste ne montre que celles hors des dossiers.
fn premiere(acces: &Acces<'_>) -> Result<Option<u64>, Erreur> {
    let html = acces.page("/admin/automations")?.ok_or_else(demande::pas_fewchat)?;
    let (premiere, dossiers) = page::liste(&html).ok_or_else(demande::pas_fewchat)?;
    if premiere.is_some() {
        return Ok(premiere);
    }
    for dossier in dossiers.iter().take(DOSSIERS_MAX) {
        // Dossier parti depuis que la liste a été lue.
        let Some(html) = acces.page(&format!("/admin/automations?folder={dossier}"))? else { continue };
        if let (Some(numero), _) = page::liste(&html).ok_or_else(demande::pas_fewchat)? {
            return Ok(Some(numero));
        }
    }
    Ok(None)
}

fn chemin(regie: &Regie) -> PathBuf {
    regie.lieux.donnees.join(NOM)
}

fn lire_copie(regie: &Regie) -> Result<Option<CopieFewchat>, Erreur> {
    let octets = match lire_borne(&chemin(regie), AUTOMATIONS_OCTETS) {
        Ok(octets) => octets,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(None),
        Err(panne) if panne.kind() == ErrorKind::FileTooLarge => Vec::new(),
        Err(panne) => return Err(disque(panne)),
    };
    let copie = serde_json::from_slice(&octets).ok();
    if copie.is_none() {
        // Une copie : la vraie liste est dans Fewchat, l'utilisateur le reconnecte.
        fs::rename(chemin(regie), regie.lieux.donnees.join("fewchat.illisible.json")).map_err(disque)?;
        regie.journal.noter(Ligne { op: &nouvel_id(), evenement: "fewchat_illisible", action: None, detail: None });
    }
    Ok(copie)
}

fn ecrire_copie(regie: &Regie, copie: &CopieFewchat) -> Result<(), Erreur> {
    let octets = serde_json::to_vec_pretty(copie).map_err(|e| disque(e.into()))?;
    if octets.len() as u64 > AUTOMATIONS_OCTETS {
        return Err(refus(CodeErreur::Plein, "Tes automations contiennent trop de texte en tout pour Régie."));
    }
    ecrire(&chemin(regie), &octets).map_err(disque)
}
