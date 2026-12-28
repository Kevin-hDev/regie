//! Fewchat connecté : Régie lit ses automations et n'y change rien. Elle ne fait que des demandes de lecture.
mod demande;
mod messages;
mod page;

use regie_langues::dit;
use crate::automations::lister;
use crate::chemins::lire_borne;
use crate::coffre::{Coffre, Secret};
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{disque, refus};
use crate::horloge::{date, maintenant, nouvel_id};
use crate::journal::Ligne;
use crate::travaux::Suivi;
use crate::Regie;
use demande::{origine, pas_fewchat, Acces};
pub use demande::COOKIE_FEWCHAT;
use regie_formats::bornes::{AUTOMATIONS_MAX, AUTOMATIONS_OCTETS};
use regie_formats::{AutomationLue, AutomationsVues, CleFewchat, CodeErreur, ConnexionFewchat, CopieFewchat, Erreur, Evenement, FewchatVu, GenreTravail, VERSION_FEWCHAT};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::mem::discriminant;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const NOM: &str = "fewchat.json";
const EN_TOUT: Duration = Duration::from_secs(10 * 60);
/// Les dossiers à ouvrir pour trouver une première automation.
const DOSSIERS_MAX: usize = 20;
pub(crate) fn trousseau() -> &'static str {
    dit!("L'ordinateur n'a pas voulu ouvrir son trousseau de mots de passe. Recommence, et accepte s'il te le demande.")
}

pub(crate) fn voir(regie: &Regie) -> Result<AutomationsVues, Erreur> {
    let mut etat = regie.etat()?;
    // L'exemple ne montre rien de l'utilisateur.
    let ici = etat.reglages.exemple.is_none();
    let copie = if ici { lire_copie(regie)? } else { None };
    let liste = lister(etat.atelier(&regie.lieux.donnees)?, copie.as_ref());
    let mut fewchat = FewchatVu { possible: ici && regie.coffre.is_some(), adresse: None, connexion: None, lu_le: None };
    if let Some(CopieFewchat { adresse, connexion, lu_le, .. }) = copie {
        (fewchat.adresse, fewchat.connexion, fewchat.lu_le) = (Some(adresse), Some(connexion), Some(lu_le));
    }
    Ok(AutomationsVues { liste, fewchat })
}

/// Son origine, si un Fewchat y montre sa page de connexion. Une fenêtre ouverte sur une mauvaise adresse resterait vide, sans rien dire.
pub(crate) fn repond(regie: &Regie, adresse: &str) -> Result<String, Erreur> {
    coffre(regie)?;
    let adresse = origine(adresse)?;
    let page = regie.travaux.sur_place(GenreTravail::ConnexionFewchat, |suivi| Acces { regie, adresse: &adresse, cle: None, arret: suivi.arret }.page("/login"))?;
    if page.is_some_and(|page| page.contains("/auth/login")) { Ok(adresse) } else { Err(pas_fewchat()) }
}

pub(crate) fn connecter(regie: &Regie, adresse: &str, cle: &CleFewchat) -> Result<AutomationsVues, Erreur> {
    let coffre = coffre(regie)?;
    let adresse = origine(adresse)?;
    let (connexion, secret) = match cle {
        CleFewchat::MotDePasse { secret } => (ConnexionFewchat::MotDePasse, secret.lire()),
        CleFewchat::Session { secret } => (ConnexionFewchat::Instagram { jusqu_au: fin_de_session(secret.lire()) }, secret.lire()),
    };
    regie.travaux.sur_place(GenreTravail::Automations, |suivi| {
        let copie = lire(regie, adresse, connexion, secret, suivi)?;
        // Après cette ligne, l'utilisateur ne peut plus renoncer : la connexion se range en entier.
        suivi.continuer()?;
        ranger(regie, coffre, secret, &copie)
    })?;
    regie.annonces.dire(Evenement::Automations);
    voir(regie)
}

fn ranger(regie: &Regie, coffre: &dyn Coffre, secret: &str, copie: &CopieFewchat) -> Result<(), Erreur> {
    let quittee = {
        let _etat = regie.etat()?;
        let quittee = lire_copie(regie)?.filter(|c| c.adresse != copie.adresse || discriminant(&c.connexion) != discriminant(&copie.connexion));
        if quittee.is_some() {
            // L'ancienne d'abord : coupée après, Régie enverrait la nouvelle clé à l'ancienne adresse, ou à la place d'un mot de passe.
            effacer(&chemin(regie)).map_err(disque)?;
        }
        quittee
    };
    // Hors du verrou de l'état : le trousseau peut attendre une réponse de l'utilisateur.
    if coffre.garder(Secret::Fewchat, secret).is_err() {
        // Il a encore l'ancienne clé : l'ancienne connexion reprend sa place.
        if let Some(ancienne) = quittee {
            let _etat = regie.etat()?;
            ecrire_copie(regie, &ancienne)?;
        }
        return Err(refus(CodeErreur::Interne, trousseau()));
    }
    let ecrite = regie.etat().and_then(|_etat| ecrire_copie(regie, copie));
    if ecrite.is_err() && !chemin(regie).exists() {
        // Pas connectée : la clé ne reste pas derrière.
        coffre.oublier(Secret::Fewchat).map_err(|_| refus(CodeErreur::Interne, trousseau()))?;
    }
    ecrite
}

pub(crate) fn relire(regie: &Regie) -> Result<AutomationsVues, Erreur> {
    let coffre = coffre(regie)?;
    let deconnecte = || refus(CodeErreur::Introuvable, dit!("Fewchat n'est pas connecté."));
    // L'adresse et la clé se lisent ensemble, à notre tour : une connexion à un autre Fewchat ne change pas l'une sans l'autre.
    let copie = regie.travaux.sur_place(GenreTravail::Automations, |suivi| {
        let CopieFewchat { adresse, connexion, .. } = lire_copie(regie)?.ok_or_else(deconnecte)?;
        let secret = coffre.lire(Secret::Fewchat).map_err(|_| refus(CodeErreur::Interne, trousseau()))?;
        let secret = secret.ok_or_else(|| refus(CodeErreur::Introuvable, dit!("La connexion à Fewchat n'est plus dans ton ordinateur. Connecte Fewchat à nouveau.")))?;
        lire(regie, adresse, connexion, &secret, suivi)
    })?;
    {
        let _etat = regie.etat()?;
        // Déconnecté ou connecté ailleurs pendant la lecture : elle ne revient pas dessus.
        let actuelle = lire_copie(regie)?.filter(|c| c.adresse == copie.adresse).ok_or_else(deconnecte)?;
        // Reconnecté pendant la lecture : la connexion la plus récente reste.
        ecrire_copie(regie, &CopieFewchat { connexion: actuelle.connexion, ..copie })?;
    }
    regie.annonces.dire(Evenement::Automations);
    voir(regie)
}

pub(crate) fn oublier(regie: &Regie) -> Result<AutomationsVues, Erreur> {
    let coffre = coffre(regie)?;
    // Une lecture en route se servirait encore de la clé oubliée.
    regie.travaux.arreter_genre(GenreTravail::Automations);
    // La clé d'abord : coupée ici, Régie se dit encore connectée et l'utilisateur recommence.
    coffre.oublier(Secret::Fewchat).map_err(|_| refus(CodeErreur::Interne, trousseau()))?;
    {
        let _etat = regie.etat()?;
        effacer(&chemin(regie)).map_err(disque)?;
    }
    regie.annonces.dire(Evenement::Automations);
    voir(regie)
}

fn coffre(regie: &Regie) -> Result<&dyn Coffre, Erreur> {
    if regie.etat()?.reglages.exemple.is_some() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Quitte l'exemple pour connecter ton Fewchat.")));
    }
    regie.coffre.as_deref().ok_or_else(|| refus(CodeErreur::ProgrammeAbsent, dit!("Régie ne sait pas garder un mot de passe sur cet ordinateur. Demande à ton IA de noter tes automations.")))
}

/// Fewchat écrit la fin de la connexion devant sa signature, en secondes.
fn fin_de_session(secret: &str) -> Option<String> {
    let secondes: u64 = secret.split_once('.')?.0.parse().ok()?;
    let fin = date(secondes.checked_mul(1000)?);
    (!fin.is_empty() && fin > maintenant()).then_some(fin)
}

/// Une page par automation, l'une après l'autre.
// ponytail: une demande à la fois, une demi-seconde par automation ; les regrouper dans un seul curl si quelqu'un en a des centaines.
fn lire(regie: &Regie, adresse: String, connexion: ConnexionFewchat, secret: &str, suivi: &Suivi<'_>) -> Result<CopieFewchat, Erreur> {
    let depart = Instant::now();
    let acces = Acces { regie, adresse: &adresse, cle: Some((&connexion, secret)), arret: suivi.arret };
    let premiere = premiere(&acces)?;
    let mut restantes: BTreeSet<u64> = premiere.into_iter().collect();
    let (mut vues, mut automations, mut octets) = (BTreeSet::new(), Vec::new(), 0);
    while let Some(numero) = restantes.pop_first() {
        if depart.elapsed() > EN_TOUT {
            return Err(refus(CodeErreur::Occupe, dit!("Fewchat répond trop lentement, Régie a arrêté. Recommence plus tard.")));
        }
        vues.insert(numero);
        // Partie depuis que la liste a été lue.
        let Some(html) = acces.page(&format!("/admin/flows/{numero}"))? else { continue };
        let lue = page::automation(&html).ok_or_else(demande::pas_fewchat)?;
        let libre = AUTOMATIONS_MAX.saturating_sub(vues.len() + restantes.len());
        let neuves: BTreeSet<u64> = lue.toutes.iter().copied().filter(|n| !vues.contains(n) && !restantes.contains(n)).take(libre).collect();
        restantes.extend(neuves);
        // Refusé dès que ça dépasse, sans attendre d'avoir tout lu et tout gardé.
        octets = serde_json::to_vec(&lue.contenu).map_or(u64::MAX, |texte| octets.saturating_add(texte.len() as u64));
        if octets > AUTOMATIONS_OCTETS {
            return Err(trop_de_texte());
        }
        automations.push(AutomationLue { numero, contenu: lue.contenu });
        suivi.avancer(vues.len() as f64 / (vues.len() + restantes.len()) as f64);
    }
    if premiere.is_some() && automations.is_empty() {
        return Err(refus(CodeErreur::Occupe, dit!("Fewchat a changé pendant la lecture. Recommence.")));
    }
    Ok(CopieFewchat { version: VERSION_FEWCHAT, adresse, connexion, lu_le: maintenant(), automations })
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

fn trop_de_texte() -> Erreur {
    refus(CodeErreur::Plein, dit!("Tes automations contiennent trop de texte en tout pour Régie."))
}

fn ecrire_copie(regie: &Regie, copie: &CopieFewchat) -> Result<(), Erreur> {
    let octets = serde_json::to_vec_pretty(copie).map_err(|e| disque(e.into()))?;
    if octets.len() as u64 > AUTOMATIONS_OCTETS {
        return Err(trop_de_texte());
    }
    ecrire(&chemin(regie), &octets).map_err(disque)
}
