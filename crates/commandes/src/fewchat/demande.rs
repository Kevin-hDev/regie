//! Une demande de lecture à Fewchat, par curl. Le mot de passe passe par son entrée : dans les arguments, tout programme le lirait.
use crate::erreurs::refus;
use crate::programmes::{executer_en_flux, Echec};
use crate::Regie;
use regie_formats::{CodeErreur, Erreur};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const DUREE_MAX: Duration = Duration::from_secs(25);
const PAGE_MAX: usize = 4 * 1024 * 1024;
const MUET: &str = "Fewchat ne répond pas. Vérifie son adresse et ta connexion à internet, puis recommence.";

pub(super) struct Acces<'a> {
    pub regie: &'a Regie,
    pub adresse: &'a str,
    pub secret: &'a str,
    pub arret: &'a AtomicBool,
}

pub(super) fn pas_fewchat() -> Erreur {
    refus(CodeErreur::DemandeInvalide, "Cette adresse ne répond pas comme un Fewchat. Reprends celle que montre ton navigateur quand ton Fewchat est ouvert.")
}

/// « https://hôte », quoi que l'utilisateur ait recopié après. Sans https, le mot de passe voyagerait en clair.
pub(super) fn origine(adresse: &str) -> Result<String, Erreur> {
    let adresse = adresse.trim();
    let suite = match adresse.split_once("://") {
        Some((protocole, suite)) if protocole.eq_ignore_ascii_case("https") => suite,
        Some(_) => return Err(refus(CodeErreur::DemandeInvalide, "L'adresse de ton Fewchat doit commencer par https://.")),
        None => adresse,
    };
    let hote = suite.split(['/', '?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    let (nom, port) = hote.split_once(':').map_or((hote.as_str(), None), |(nom, port)| (nom, Some(port)));
    let nom_tient = nom.starts_with(|c: char| c.is_ascii_alphanumeric()) && nom.len() <= 253 && nom.bytes().all(|o| o.is_ascii_alphanumeric() || o == b'.' || o == b'-');
    if nom_tient && port.is_none_or(|p| p.parse::<u16>().is_ok_and(|p| p > 0)) {
        Ok(format!("https://{hote}"))
    } else {
        Err(refus(CodeErreur::DemandeInvalide, "Cette adresse n'est pas entière. Recopie celle que montre ton navigateur quand ton Fewchat est ouvert."))
    }
}

impl Acces<'_> {
    /// None : cette page n'existe pas, ou plus.
    pub(super) fn page(&self, chemin: &str) -> Result<Option<String>, Erreur> {
        let absent = |_| refus(CodeErreur::ProgrammeAbsent, "Il manque curl, le programme qui va lire Fewchat. Installe-le, puis relance Régie.");
        let mut commande = self.regie.medias.programmes.curl().map_err(absent)?;
        // Sans `--location` : le mot de passe ne suit pas un renvoi vers un autre site.
        commande.args(["--disable", "--config", "-", "--proto", "=https", "--silent", "--max-time", "20", "--write-out", r"\n%{http_code}"]);
        commande.arg(format!("{}{chemin}", self.adresse));
        let mut reglage = Some(format!("user = \"cli:{}\"\n", self.secret.replace('\\', r"\\").replace('"', "\\\"")));
        let mut nourrir = |tampon: &mut Vec<u8>| {
            tampon.extend(reglage.take().unwrap_or_default().into_bytes());
            Ok(())
        };
        let mut recu = Vec::new();
        let mut borner = |morceau: &[u8]| {
            if recu.len() + morceau.len() > PAGE_MAX {
                return Err(Echec::Refuse);
            }
            recu.extend_from_slice(morceau);
            Ok(())
        };
        executer_en_flux(commande, DUREE_MAX, self.arret, Some(&mut nourrir), &mut borner).map_err(|echec| match echec {
            Echec::Refuse | Echec::TropLong => refus(CodeErreur::Occupe, MUET),
            autre => autre.dire(MUET),
        })?;
        let recu = String::from_utf8_lossy(&recu);
        let (page, code) = recu.rsplit_once('\n').unwrap_or_default();
        match code {
            "200" => Ok(Some(page.to_owned())),
            "404" => Ok(None),
            "401" | "403" => Err(refus(CodeErreur::DemandeInvalide, "Fewchat refuse ce mot de passe. Vérifie-le, puis connecte Fewchat à nouveau.")),
            _ if code.starts_with('5') || code == "429" => Err(refus(CodeErreur::Occupe, MUET)),
            _ => Err(pas_fewchat()),
        }
    }
}
