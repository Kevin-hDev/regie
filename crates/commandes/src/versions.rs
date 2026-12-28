//! La nouvelle version de Régie : une demande à GitHub par heure au plus, ou tout de suite quand l'utilisateur le veut. L'installer : `mise_a_jour`.
use crate::annonces::Annonces;
use crate::erreurs::{detail, refus};
use crate::etat::{self, Etat};
use crate::horloge::{instant, maintenant, millis, nouvel_id};
use crate::journal::{Journal, Ligne};
use crate::programmes::{executer_en_flux, Echec};
use crate::reglages::ecrire_reglages;
use crate::Regie;
use regie_formats::bornes::VERSION_RELUE_S;
use regie_formats::{CodeErreur, Erreur, Evenement, ReglagesOrdinateur, VersionVue, Versions, DEPOT};
use regie_langues::dit;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, UNIX_EPOCH};

const ENTRE_DEUX: Duration = Duration::from_secs(VERSION_RELUE_S);
const DUREE_MAX: Duration = Duration::from_secs(15);
const SORTIE_MAX: usize = 64 * 1024;

#[derive(Default)]
pub(crate) struct Demande {
    arret: Arc<AtomicBool>,
    /// Coupé quand le fil est fini, même par une panique.
    fini: Mutex<Option<Receiver<()>>>,
}

impl Demande {
    fn fil(&self) -> MutexGuard<'_, Option<Receiver<()>>> {
        self.fini.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[cfg(all(test, unix))]
    pub(crate) fn attendre(&self) {
        if let Some(fini) = self.fil().take() {
            assert_eq!(fini.recv_timeout(Duration::from_secs(10)), Err(RecvTimeoutError::Disconnected));
        }
    }
}

/// Ce que le fil garde : jamais `Regie`, qui l'attend en se fermant.
struct Retour {
    etat: Arc<Mutex<Etat>>,
    annonces: Arc<Annonces>,
    journal: Arc<Journal>,
    donnees: PathBuf,
    version_appli: String,
}

/// Ce qui est su. S'il date, la question repart à GitHub : la réponse s'annoncera.
pub(crate) fn voir(regie: &Regie) -> Result<VersionVue, Erreur> {
    chercher(regie);
    vue(regie)
}

/// Le bouton « Chercher maintenant » : la question part même dans l'heure, même la recherche éteinte, et la réponse s'attend.
pub(crate) fn demander(regie: &Regie) -> Result<VersionVue, Erreur> {
    let commande = partir(regie, &mut *regie.etat()?)?;
    let lue = lire(commande, &regie.versions.arret).and_then(|numero| Retour::de(regie).noter_lue(numero));
    if lue.is_err() {
        noter(&regie.journal, "version_non_lue");
    }
    lue.and_then(|()| vue(regie))
}

fn vue(regie: &Regie) -> Result<VersionVue, Erreur> {
    let versions = regie.etat()?.reglages.versions.clone();
    Ok(VersionVue { chercher: versions.chercher, nouvelle: nouvelle(&versions, &regie.version_appli), installable: regie.installateur.is_some(), depot: DEPOT.into(), page: format!("{DEPOT}/releases/latest") })
}

/// Le numéro à installer.
pub(crate) fn sortie(regie: &Regie) -> Result<Option<String>, Erreur> {
    Ok(nouvelle(&regie.etat()?.reglages.versions, &regie.version_appli))
}

pub(crate) fn regler(regie: &Regie, oui: bool) -> Result<VersionVue, Erreur> {
    let note = {
        let mut etat = regie.etat()?;
        let mut voulus = etat.reglages.clone();
        voulus.versions.chercher = oui;
        let note = ecrire_reglages(&regie.lieux.donnees, &voulus);
        // Éteint, il l'est même quand le disque refuse de le retenir : l'utilisateur le croirait éteint.
        if note.is_ok() || !oui {
            etat.reglages = voulus;
        }
        note
    };
    note.and_then(|()| voir(regie))
}

fn chercher(regie: &Regie) {
    let Some(commande) = preparer(regie) else { return };
    let retour = Retour::de(regie);
    let arret = Arc::clone(&regie.versions.arret);
    let (fil, fini) = channel();
    let lance = std::thread::Builder::new().name("version".into()).spawn(move || {
        let _fil = fil;
        if lire(commande, &arret).and_then(|numero| retour.noter_lue(numero)).is_err() {
            detail();
            noter(&retour.journal, "version_non_lue");
        }
    });
    match lance {
        Ok(_) => *regie.versions.fil() = Some(fini),
        Err(_) => noter(&regie.journal, "version_non_lue"),
    }
}

/// La commande à lancer, s'il y a lieu.
fn preparer(regie: &Regie) -> Option<Command> {
    let mut etat = regie.etat().ok()?;
    let versions = &etat.reglages.versions;
    if !versions.chercher || versions.demandee_le.as_deref().is_some_and(recente) {
        return None;
    }
    partir(regie, &mut etat)
        .inspect_err(|_| {
            // Le détail d'un disque en panne ne doit pas passer à l'action suivante.
            detail();
            noter(&regie.journal, "version_non_lue");
        })
        .ok()
}

/// La demande est notée avant de partir : coupée au milieu, elle ne se répète pas aussitôt.
fn partir(regie: &Regie, etat: &mut Etat) -> Result<Command, Erreur> {
    let mut voulus: ReglagesOrdinateur = etat.reglages.clone();
    voulus.versions.demandee_le = Some(maintenant());
    let mut commande = regie.medias.programmes.curl()?;
    ecrire_reglages(&regie.lieux.donnees, &voulus)?;
    etat.reglages = voulus;
    // Sans `--location` : l'adresse du renvoi dit la dernière version, et c'est tout ce qu'on lit.
    commande.args(["--disable", "--proto", "=https", "--silent", "--head", "--max-time", "10", "--max-filesize", "65536", "--write-out", r"\n%{redirect_url}"]);
    commande.arg(format!("{DEPOT}/releases/latest"));
    Ok(commande)
}

/// Dans le futur ou illisible : ancienne.
fn recente(date: &str) -> bool {
    let maintenant = UNIX_EPOCH + Duration::from_millis(millis());
    instant(date).and_then(|le| maintenant.duration_since(le).ok()).is_some_and(|ecart| ecart < ENTRE_DEUX)
}

fn lire(commande: Command, arret: &AtomicBool) -> Result<String, Erreur> {
    let mut recu = Vec::new();
    let mut borner = |morceau: &[u8]| {
        if recu.len() + morceau.len() > SORTIE_MAX {
            return Err(Echec::Refuse);
        }
        recu.extend_from_slice(morceau);
        Ok(())
    };
    executer_en_flux(commande, DUREE_MAX, arret, None, &mut borner)
        .map_err(|_| Erreur { reessayable: true, ..refus(CodeErreur::Interne, dit!("Régie n'a pas pu joindre GitHub. Vérifie ta connexion, puis réessaie.")) })?;
    numero(&String::from_utf8_lossy(&recu))
        .ok_or_else(|| Erreur { reessayable: true, ..refus(CodeErreur::Interne, dit!("GitHub a répondu, mais sans numéro de version. Réessaie plus tard.")) })
}

/// La réponse est une donnée étrangère : sa dernière ligne est exactement l'adresse d'une version, ou rien.
fn numero(sortie: &str) -> Option<String> {
    let ligne = sortie.rsplit('\n').next()?;
    let numero = ligne.strip_prefix(DEPOT)?.strip_prefix("/releases/tag/v")?;
    nombres(numero).map(|_| numero.to_owned())
}

/// `a.b.c` : comparés comme des nombres, jamais comme du texte.
fn nombres(numero: &str) -> Option<[u32; 3]> {
    let mut parties = numero.split('.').map(|p| {
        let propre = p.bytes().all(|o| o.is_ascii_digit()) && (p == "0" || !p.starts_with('0'));
        propre.then(|| p.parse::<u32>().ok()).flatten()
    });
    let trois = [parties.next()??, parties.next()??, parties.next()??];
    parties.next().is_none().then_some(trois)
}

fn nouvelle(versions: &Versions, version_appli: &str) -> Option<String> {
    let lue = versions.lue.as_ref()?;
    (nombres(lue)? > nombres(version_appli)?).then(|| lue.clone())
}

impl Retour {
    fn de(regie: &Regie) -> Self {
        Self { etat: Arc::clone(&regie.etat), annonces: Arc::clone(&regie.annonces), journal: Arc::clone(&regie.journal), donnees: regie.lieux.donnees.clone(), version_appli: regie.version_appli.clone() }
    }

    fn noter_lue(&self, numero: String) -> Result<(), Erreur> {
        // Régie fermée : plus rien ne s'écrit.
        let Ok(mut etat) = etat::ouvrir(&self.etat) else { return Ok(()) };
        let avant = nouvelle(&etat.reglages.versions, &self.version_appli);
        let mut voulus = etat.reglages.clone();
        voulus.versions.lue = Some(numero);
        ecrire_reglages(&self.donnees, &voulus)?;
        let change = nouvelle(&voulus.versions, &self.version_appli) != avant;
        etat.reglages = voulus;
        drop(etat);
        // Une version s'annonce une fois, pas chaque heure.
        if change {
            self.annonces.dire(Evenement::Version);
        }
        Ok(())
    }
}

/// Lève le drapeau, qui arrête `curl`, puis attend le fil.
pub(crate) fn fermer(regie: &Regie, echeance: Instant) {
    regie.versions.arret.store(true, Ordering::Relaxed);
    if let Some(fini) = regie.versions.fil().take() {
        if fini.recv_timeout(echeance.saturating_duration_since(Instant::now())) == Err(RecvTimeoutError::Timeout) {
            noter(&regie.journal, "version_abandonnee");
        }
    }
}

fn noter(journal: &Journal, evenement: &str) {
    journal.noter(Ligne { op: &nouvel_id(), evenement, action: None, detail: None });
}
