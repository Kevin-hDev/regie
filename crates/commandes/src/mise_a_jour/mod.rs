//! Mettre Régie à jour : télécharger la version sortie, vérifier qu'elle vient bien de Régie, puis laisser l'appli se remplacer.
mod signature;

use regie_langues::dit;
use crate::ecriture::retirer_temporaire;
use crate::erreurs::{disque, refus};
use crate::medias::Medias;
use crate::pose::place;
use crate::programmes::{arrete, Echec};
use crate::telechargement::recevoir;
use crate::travaux::{Suivi, Travaux};
use crate::{versions, Regie};
use regie_formats::{CodeErreur, Erreur, GenreTravail, Travail, DEPOT};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const CLE: &str = "mise-a-jour";
/// Bien plus que Régie n'en pèse.
const OCTETS_MAX: u64 = 200 * 1024 * 1024;
const SIGNATURE_OCTETS_MAX: u64 = 8 * 1024;
const REGARD: Duration = Duration::from_millis(250);
fn pas_ici() -> &'static str {
    dit!("Régie ne peut pas se mettre à jour toute seule ici. Télécharge la nouvelle version sur sa page, dans les réglages, à la ligne À propos.")
}
fn pas_recue() -> &'static str {
    dit!("La mise à jour n'a pas pu se télécharger. Vérifie ta connexion, puis réessaie. Si ça recommence, prends-la sur sa page, dans les réglages, à la ligne À propos.")
}
fn pas_la_bonne() -> &'static str {
    dit!("Le fichier reçu n'est pas celui de Régie : il est effacé, et rien n'a été installé. Réessaie plus tard.")
}

/// Le fichier vérifié, puis le numéro de la version.
pub type Installer = dyn Fn(&Path, &str) -> Result<(), Erreur> + Send + Sync;

/// Ce que l'appli sait faire sur cet ordinateur. Sans lui, Régie renvoie à la page de la version.
pub struct Installateur {
    /// La clé publique de Régie.
    pub cle: String,
    /// Le fichier d'une version pour cet ordinateur, tel qu'il se nomme sur sa page.
    pub fichier: fn(&str) -> String,
    /// Reçoit le fichier vérifié et son numéro. Si tout va bien, Régie se ferme puis se rouvre.
    pub installer: Box<Installer>,
}

fn dossier(donnees: &Path) -> PathBuf {
    donnees.join("mise-a-jour")
}

/// À l'ouverture : le fichier d'une mise à jour finie, ou coupée, ne sert plus.
pub(crate) fn ranger(donnees: &Path) {
    match fs::remove_dir_all(dossier(donnees)) {
        Err(panne) if panne.kind() != ErrorKind::NotFound => eprintln!("mise à jour non rangée : {:?}", panne.kind()),
        _ => {}
    }
}

pub(crate) fn lancer(regie: &Regie) -> Result<Travail, Erreur> {
    let installateur = regie.installateur.clone().ok_or_else(|| refus(CodeErreur::DemandeInvalide, pas_ici()))?;
    let numero = versions::sortie(regie)?.ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Régie est déjà à jour.")))?;
    let dossier = dossier(&regie.lieux.donnees);
    fs::create_dir_all(&dossier).map_err(disque)?;
    place::verifier(&[(&dossier, OCTETS_MAX)])?;
    let (medias, travaux) = (Arc::clone(&regie.medias), Arc::clone(&regie.travaux));
    regie.travaux.lancer(GenreTravail::MiseAJour, None, Some(CLE.into()), move |suivi| {
        let fichier = dossier.join((installateur.fichier)(&numero));
        let recu = telecharger(&medias, &installateur, &numero, &fichier, suivi).and_then(|()| {
            attendre_les_autres(&travaux, suivi)?;
            (installateur.installer)(&fichier, &numero)
        });
        if recu.is_err() {
            retirer_temporaire(&fichier);
        }
        recu.map(|()| None)
    })
}

fn telecharger(medias: &Medias, installateur: &Installateur, numero: &str, fichier: &Path, suivi: &Suivi<'_>) -> Result<(), Erreur> {
    let nom = (installateur.fichier)(numero);
    let adresse = format!("{DEPOT}/releases/download/v{numero}/{nom}");
    let (preuve, entetes) = (fichier.with_file_name("signature"), fichier.with_file_name("entetes"));
    // Un reste d'hier ne se mélange pas à ce qui arrive.
    [fichier, &preuve, &entetes].into_iter().for_each(retirer_temporaire);
    let prendre = |adresse: &str, vers: &Path, max: u64, guet: &mut dyn FnMut(u64)| {
        let curl = medias.programmes.curl().map_err(|_| refus(CodeErreur::ProgrammeAbsent, pas_ici()))?;
        recevoir(curl, &["--dump-header", "entetes"], adresse, vers, max, suivi.arret, guet).map_err(|echec| match echec {
            Echec::Arrete => arrete(),
            Echec::Disque(panne) => disque(panne),
            _ => refus(CodeErreur::SourceAbsente, pas_recue()),
        })
    };
    prendre(&format!("{adresse}.sig"), &preuve, SIGNATURE_OCTETS_MAX, &mut |_| {})?;
    retirer_temporaire(&entetes);
    let mut taille = None;
    prendre(&adresse, fichier, OCTETS_MAX, &mut |la| {
        taille = taille.or_else(|| annoncee(&fs::read_to_string(&entetes).ok()?));
        if let Some(taille) = taille {
            suivi.avancer(la as f64 / taille as f64);
        }
    })?;
    let signature = fs::read_to_string(&preuve).unwrap_or_default();
    if signature::vient_de_regie(fichier, &nom, &signature, &installateur.cle, suivi.arret)? { Ok(()) } else { Err(refus(CodeErreur::FichierIllisible, pas_la_bonne())) }
}

/// La taille du fichier, dans la dernière réponse du serveur. Les renvois, avant elle, annoncent zéro ; une ligne sans sa fin n'est pas encore toute écrite.
fn annoncee(entetes: &str) -> Option<u64> {
    let derniere = entetes.rsplit_once('\n')?.0.lines().filter_map(|l| l.split_once(':')).rfind(|(nom, _)| nom.eq_ignore_ascii_case("content-length"))?;
    derniere.1.trim().parse().ok().filter(|&octets| octets > 0)
}

/// Une conversion ou une écoute en route se termine d'abord : se fermer la perdrait.
fn attendre_les_autres(travaux: &Travaux, suivi: &Suivi<'_>) -> Result<(), Erreur> {
    suivi.avancer(1.0);
    while travaux.autres_que(GenreTravail::MiseAJour) {
        suivi.continuer()?;
        std::thread::sleep(REGARD);
    }
    suivi.continuer()
}
