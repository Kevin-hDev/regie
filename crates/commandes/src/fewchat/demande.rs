//! Une demande de lecture à Fewchat.
use regie_langues::dit;
use crate::demande_web::{DemandeWeb, ReponseWeb};
use crate::erreurs::refus;
use crate::Regie;
use regie_formats::{CodeErreur, ConnexionFewchat, Erreur};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const DUREE_MAX: Duration = Duration::from_secs(20);
/// Le nom sous lequel Fewchat dépose une connexion dans le navigateur.
pub const COOKIE_FEWCHAT: &str = "dms_session";
const PAGE_MAX: usize = 4 * 1024 * 1024;
fn muet() -> &'static str {
    dit!("Fewchat ne répond pas. Vérifie son adresse et ta connexion à internet, puis recommence.")
}

pub(super) struct Acces<'a> {
    pub regie: &'a Regie,
    pub adresse: &'a str,
    /// Aucune pour sa page de connexion, ouverte à tous.
    pub cle: Option<(&'a ConnexionFewchat, &'a str)>,
    pub arret: &'a AtomicBool,
}

pub(super) fn pas_fewchat() -> Erreur {
    refus(CodeErreur::DemandeInvalide, dit!("Cette adresse ne répond pas comme un Fewchat. Reprends celle que montre ton navigateur quand ton Fewchat est ouvert."))
}

/// « https://hôte », quoi que l'utilisateur ait recopié après. Sans https, la clé voyagerait en clair.
pub(super) fn origine(adresse: &str) -> Result<String, Erreur> {
    let adresse = adresse.trim();
    let suite = match adresse.split_once("://") {
        Some((protocole, suite)) if protocole.eq_ignore_ascii_case("https") => suite,
        Some(_) => return Err(refus(CodeErreur::DemandeInvalide, dit!("L'adresse de ton Fewchat doit commencer par https://."))),
        None => adresse,
    };
    let hote = suite.split(['/', '?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    let (nom, port) = hote.split_once(':').map_or((hote.as_str(), None), |(nom, port)| (nom, Some(port)));
    let nom_tient = nom.starts_with(|c: char| c.is_ascii_alphanumeric()) && nom.len() <= 253 && nom.bytes().all(|o| o.is_ascii_alphanumeric() || o == b'.' || o == b'-');
    if nom_tient && port.is_none_or(|p| p.parse::<u16>().is_ok_and(|p| p > 0)) {
        Ok(format!("https://{hote}"))
    } else {
        Err(refus(CodeErreur::DemandeInvalide, dit!("Cette adresse n'est pas entière. Recopie celle que montre ton navigateur quand ton Fewchat est ouvert.")))
    }
}

impl Acces<'_> {
    /// None : cette page n'existe pas, ou plus.
    pub(super) fn page(&self, chemin: &str) -> Result<Option<String>, Erreur> {
        let reglages = self.cle.map(|(connexion, secret)| match connexion {
            ConnexionFewchat::Instagram { .. } => ("cookie", format!("{COOKIE_FEWCHAT}={secret}")),
            ConnexionFewchat::MotDePasse => ("user", format!("cli:{secret}")),
        });
        let par_instagram = matches!(self.cle, Some((ConnexionFewchat::Instagram { .. }, _)));
        let demande = DemandeWeb { adresse: &format!("{}{chemin}", self.adresse), reglages: reglages.into_iter().collect(), entete: "", duree_max: DUREE_MAX, taille_max: PAGE_MAX };
        let absent = refus(CodeErreur::ProgrammeAbsent, dit!("Il manque curl, le programme qui va lire Fewchat. Installe-le, puis relance Régie."));
        let ReponseWeb { code, texte, .. } = demande.envoyer(self.regie, self.arret, absent, refus(CodeErreur::Occupe, muet()))?;
        match code.as_str() {
            "200" => Ok(Some(texte)),
            "404" => Ok(None),
            // Fewchat renvoie vers sa page de connexion quand la connexion est finie.
            "302" | "401" | "403" if par_instagram => Err(refus(CodeErreur::DemandeInvalide, dit!("Ta connexion à Fewchat est terminée. Connecte Fewchat à nouveau."))),
            "401" | "403" => Err(refus(CodeErreur::DemandeInvalide, dit!("Fewchat refuse ce mot de passe. Vérifie-le, puis connecte Fewchat à nouveau."))),
            _ if code.starts_with('5') || code == "429" => Err(refus(CodeErreur::Occupe, muet())),
            _ => Err(pas_fewchat()),
        }
    }
}
