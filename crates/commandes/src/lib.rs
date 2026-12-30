//! Tout ce que fait Régie, sans Tauri ni écran. La fenêtre, le banc et la porte des IA passent par `Regie::agir`.
mod aiguillage;
mod annonces;
mod atelier;
mod auteur;
mod automations;
mod autorisations;
mod bibliotheque;
mod branchements;
mod bruitages_livres;
mod cache;
mod chemins;
mod cibles;
mod coffre;
mod comptes;
mod controle;
mod couverture;
mod couvertures;
mod demande_web;
mod demarrage;
mod emplacement;
mod ecriture;
mod emporter;
mod envoi;
mod erreurs;
mod etapes;
mod etat;
mod exemple;
mod fabriques;
mod fewchat;
mod fiches;
mod fusion;
mod guide;
mod historique;
mod horloge;
mod idees;
mod questions;
pub use coffre::{Coffre, PanneCoffre, Secret};
mod identite;
mod journal;
mod lecons;
mod legendes;
mod medias;
mod menage;
mod metricool;
mod mise_a_jour;
mod modele_ecoute;
mod montages;
mod musique;
mod noms;
mod nouvelles;
mod ordinateur;
mod outils;
mod paroles;
mod polices;
mod porte_ia;
mod pose;
mod preferences;
mod programmes;
mod recherche;
mod reconnaitre;
mod reglages;
mod reperes;
mod retours;
mod sauvegardes;
mod sorties;
mod sources;
mod telechargement;
mod textes;
mod travaux;
mod verrou;
mod versions;
mod videos;
mod vues;

#[cfg(test)]
mod essais;

use regie_langues::dit;
use annonces::Annonces;
use controle::Analyses;
pub use envoi::AdresseLocale;
pub use fewchat::COOKIE_FEWCHAT;
pub use metricool::Navigateur;
use envoi::Envois;
use etat::Etat;
use journal::{nom_de, Journal, Ligne};
use medias::Medias;
use menage::Menage;
pub use menage::{Corbeille, PanneCorbeille};
use modele_ecoute::Modele;
pub use mise_a_jour::Installateur;
pub use montages::export::statut_de_l_envoi;
pub use modele_ecoute::ModeleAttendu;
pub use nouvelles::{Nouvelle, Nouvelles};
pub use ordinateur::Ordinateur;
pub use reconnaitre::extensions;
use regie_formats::bornes::ENVOI_S;
use regie_formats::{Action, Cible, CodeErreur, Erreur, Evenement, Id, Reponse};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use travaux::Travaux;

const FERMETURE_MAX: Duration = Duration::from_secs(5);

pub struct Lieux {
    /// Réglages de l'ordinateur, cache et journal.
    pub donnees: PathBuf,
    /// Où proposer le premier atelier.
    pub personnel: PathBuf,
}

#[derive(Default)]
pub struct Programmes {
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
    /// `whisper-cli`, de whisper.cpp.
    pub whisper: Option<PathBuf>,
    pub curl: Option<PathBuf>,
    /// Claude Code.
    pub claude: Option<PathBuf>,
}

pub struct Regie {
    lieux: Lieux,
    version_appli: String,
    journal: Arc<Journal>,
    // ponytail: un seul verrou, les actions courtes passent une par une ; relevés, programmes et copies vivent hors de lui.
    etat: Arc<Mutex<Etat>>,
    /// Entrer dans l'exemple ou en sortir, un seul à la fois. Pris avant `etat`, qui reste libre pendant que les fichiers s'écrivent.
    exemple: Mutex<()>,
    annonces: Arc<Annonces>,
    travaux: Arc<Travaux>,
    medias: Arc<Medias>,
    export: Arc<montages::export::Reception>,
    prises: Arc<montages::prise::Prises>,
    /// Les images qu'une IA demande : à part, pour avancer pendant un export.
    vues: Arc<montages::export::Reception>,
    analyses: Arc<Analyses>,
    modele: Arc<Modele>,
    outils: Arc<outils::Outils>,
    menage: Arc<Menage>,
    corbeille: Option<Corbeille>,
    coffre: Option<Box<dyn Coffre>>,
    navigateur: Option<Navigateur>,
    ordinateur: Option<Arc<dyn Ordinateur>>,
    /// La copie de Metricool, une écriture à la fois. Pris avant `etat`.
    metricool: Mutex<()>,
    /// Une sauvegarde ou un retour à la fois. Pris avant `etat`.
    sauvegardes: Mutex<()>,
    envois: Arc<Envois>,
    relecture: sources::Relecture,
    reseau: Option<Arc<AdresseLocale>>,
    porte_ia: porte_ia::PorteIa,
    versions: versions::Demande,
    installateur: Option<Arc<Installateur>>,
}

impl Regie {
    /// L'atelier noté n'est ouvert qu'à la première demande : `demarrage` peut ainsi dire qu'il est occupé.
    pub fn ouvrir(lieux: Lieux, programmes: Programmes, version_appli: &str) -> Result<Self, Erreur> {
        std::fs::create_dir_all(&lieux.donnees).map_err(erreurs::disque)?;
        let (mut reglages, mis_de_cote) = reglages::lire(&lieux.donnees)?;
        // Avant tout message. Sans choix, celle que l'appli a lue de l'ordinateur.
        if let Some(langue) = reglages.langue {
            regie_langues::parler(langue);
        }
        let journal = Arc::new(Journal::new(&lieux.donnees));
        // Une ouverture sans fermeture avant elle : Régie ou l'ordinateur s'est arrêté d'un coup.
        journal.noter(Ligne { op: &horloge::nouvel_id(), evenement: "ouverture", action: None, detail: Some(format!("{version_appli} {}", std::env::consts::OS)) });
        if mis_de_cote {
            journal.noter(Ligne { op: &horloge::nouvel_id(), evenement: "reglages_illisibles", action: None, detail: None });
        }
        mise_a_jour::ranger(&lieux.donnees);
        for provisoires in [montages::export::provisoires, montages::prise::provisoires] {
            ecriture::vider_les_provisoires(&provisoires(&lieux.donnees));
        }
        // Le fil n'est pas attendu : ni l'ouverture ni la fermeture ne dépendent d'un disque absent.
        drop(montages::export::restes::nettoyer(&lieux.donnees));
        exemple::reprendre(&lieux.donnees, &mut reglages, &journal);
        let cache_octets = reglages.preferences.cache_octets();
        let etat = Etat { ferme: false, autorisations: Default::default(), reglages, atelier: None, sons: Default::default(), sauvegarde_ratee: None, annonces: Vec::new() };
        let annonces = Arc::new(Annonces::default());
        let travaux = Arc::new(Travaux::new(Arc::clone(&annonces), Arc::clone(&journal)));
        let medias = Arc::new(Medias::new(&lieux.donnees, programmes, Arc::clone(&travaux), Arc::clone(&annonces), cache_octets));
        let modele = Arc::new(Modele::new(ModeleAttendu::default(), &lieux.donnees, Arc::clone(&medias), Arc::clone(&annonces)));
        let envois = Arc::new(Envois::new(Arc::clone(&annonces), Duration::from_secs(ENVOI_S)));
        Ok(Self { lieux, version_appli: version_appli.into(), journal, etat: Arc::new(Mutex::new(etat)), exemple: Mutex::default(), annonces, travaux, medias, export: Arc::default(), prises: Arc::default(), vues: Arc::default(), analyses: Arc::default(), modele, outils: Arc::default(), relecture: Default::default(), menage: Arc::default(), corbeille: None, coffre: None, navigateur: None, ordinateur: None, metricool: Mutex::default(), sauvegardes: Mutex::default(), envois, reseau: None, porte_ia: Default::default(), versions: Default::default(), installateur: None })
    }

    /// Une fois l'oreille posée : rouvre la porte des IA si l'utilisateur l'a laissée ouverte.
    pub fn reprendre_porte_ia(self: &Arc<Self>) {
        porte_ia::reprendre(self);
    }

    /// Une IA est passée il y a moins de `repos`, ou un travail continue. Porte fermée : non.
    pub fn sert_une_ia(&self, repos: Duration) -> bool {
        porte_ia::sert(self, repos) || (porte_ia::sert(self, Duration::MAX) && self.travaux.en_cours())
    }

    /// L'utilisateur revient dans Régie : ce qui a bougé dans ses dossiers se voit sans rien demander.
    pub fn relire_seule(&self) {
        sources::relire_seule(self);
    }

    /// À demander après une action : vrai, il faut `relire_seule`.
    pub fn un_dossier_attend(&self) -> bool {
        sources::un_dossier_attend(self)
    }

    fn etat(&self) -> Result<MutexGuard<'_, Etat>, Erreur> {
        etat::ouvrir(&self.etat)
    }

    /// Vérifie la demande, l'exécute, rend la réponse qui porte le même nom.
    pub fn agir(&self, action: Action) -> Result<Reponse, Erreur> {
        let op = horloge::nouvel_id();
        let nom = nom_de(&action);
        self.journal.noter(Ligne { op: &op, evenement: "debut", action: Some(&nom), detail: None });
        erreurs::detail();
        erreurs::remis();
        let resultat = action.verifier().and_then(|()| porte_ia::droits::verifier(self, &action)).and_then(|()| aiguillage::aiguiller(self, action));
        let (evenement, detail) = match &resultat {
            Ok(_) => ("fin", erreurs::remis()),
            Err(e) => ("echec", Some(format!("{:?} {:?}", e.code, erreurs::detail()))),
        };
        self.journal.noter(Ligne { op: &op, evenement, action: Some(&nom), detail });
        etat::diffuser(&self.etat, &self.annonces);
        resultat
    }

    /// Un dossier ou des fichiers que l'utilisateur vient de choisir ou de déposer. Rend les `lieu` à redonner dans une action.
    pub fn autoriser(&self, lieux: &[PathBuf]) -> Result<Vec<String>, Erreur> {
        self.etat()?.autorisations.ajouter(lieux)
    }

    /// L'origine de ce Fewchat s'il répond, avant d'ouvrir une fenêtre dessus.
    pub fn fewchat_repond(&self, adresse: &str) -> Result<String, Erreur> {
        fewchat::repond(self, adresse)
    }

    /// Le fichier derrière une adresse de média, ou un refus.
    pub fn media(&self, adresse: &str) -> Result<PathBuf, Erreur> {
        self.medias.fichier(adresse).ok_or_else(|| erreurs::refus(CodeErreur::Introuvable, dit!("Ce média n'est plus disponible. Rouvre la vidéo.")))
    }

    /// Un morceau de la vidéo que la page fabrique : sa place dans le fichier, et l'image déjà dessinée. Vide, il dit seulement que la
    /// page est là. En secours, une image entière et son rang.
    pub fn recevoir_export(&self, travail: &str, place: u64, image: u32, octets: &[u8]) -> Result<(), Erreur> {
        match self.export.recevoir(travail, place, image, octets) {
            Err(e) if e.code == CodeErreur::Introuvable => self.vues.recevoir(travail, place, image, octets),
            recu => recu,
        }
    }

    /// Un morceau de ce que le micro rend, à sa place dans la prise.
    pub fn recevoir_prise(&self, prise: &str, place: u64, octets: &[u8]) -> Result<(), Erreur> {
        self.prises.recevoir(prise, place, octets)
    }

    /// Fermer Régie le ferait perdre.
    pub fn exporte(&self) -> bool {
        self.travaux.en_route(regie_formats::GenreTravail::Export)
    }

    /// Le chemin réel de ce que l'utilisateur veut montrer ou glisser dehors.
    pub fn montrable(&self, cible: &Cible) -> Result<PathBuf, Erreur> {
        cibles::chemin(self, cible).map(chemins::pour_le_systeme)
    }

    /// Le chemin réel d'un fichier d'une vidéo.
    pub(crate) fn fichier(&self, video: &Id, chemin: &str) -> Result<PathBuf, Erreur> {
        let mut etat = self.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&self.lieux.donnees)?;
        sources.fichier(atelier.video(video)?, chemin)
    }

    /// La sauvegarde du jour, si elle manque. À appeler de temps en temps, hors du fil des écrans. Vrai : elle vient d'être faite.
    pub fn sauvegarder_du_jour(&self) -> Result<bool, Erreur> {
        let faite = sauvegardes::du_jour(self);
        sauvegardes::noter(self, faite.as_ref().err());
        etat::diffuser(&self.etat, &self.annonces);
        faite
    }

    /// Fermer la fenêtre laisse Régie tourner. Faux aussi une fois Régie fermée.
    pub fn reste_ouverte(&self) -> bool {
        self.etat().is_ok_and(|etat| etat.reglages.preferences.rester_ouverte)
    }

    /// Sombre aussi une fois Régie fermée.
    pub fn theme(&self) -> regie_formats::Theme {
        self.etat().map(|etat| etat.reglages.preferences.theme).unwrap_or_default()
    }

    /// Une seule oreille : la dernière posée.
    pub fn ecouter(&self, oreille: Box<dyn Fn(Evenement) + Send + Sync>) {
        self.annonces.ecouter(oreille);
    }

    /// Plus rien ne démarre, ce qui tourne est arrêté puis attendu, cinq secondes au plus ; le verrou de l'atelier part en dernier.
    pub fn fermer(&self) {
        let echeance = Instant::now() + FERMETURE_MAX;
        let etat = || self.etat.lock().unwrap_or_else(|e| e.into_inner());
        let deja = std::mem::replace(&mut etat().ferme, true);
        porte_ia::fermer(self, echeance);
        versions::fermer(self, echeance);
        if !self.travaux.fermer(echeance) {
            self.journal.noter(Ligne { op: &horloge::nouvel_id(), evenement: "travaux_abandonnes", action: None, detail: None });
        }
        self.prises.vider();
        self.medias.fermer(echeance);
        etat().atelier = None;
        if !deja {
            self.journal.noter(Ligne { op: &horloge::nouvel_id(), evenement: "fermeture", action: None, detail: None });
        }
    }
}

/// Une `Regie` lâchée sans être fermée ne laisse aucun programme derrière elle.
impl Drop for Regie {
    fn drop(&mut self) {
        self.fermer();
    }
}
