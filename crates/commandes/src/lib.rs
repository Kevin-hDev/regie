//! Tout ce que fait Régie, sans Tauri ni écran. La fenêtre, le banc et la porte des IA passent par `Regie::agir`.
mod aiguillage;
mod annonces;
mod atelier;
mod auteur;
mod automations;
mod autorisations;
mod bibliotheque;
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
mod musique;
mod noms;
mod outils;
mod paroles;
mod porte_ia;
mod pose;
mod programmes;
mod recherche;
mod reconnaitre;
mod reglages;
mod reperes;
mod retours;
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
pub use modele_ecoute::ModeleAttendu;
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
    analyses: Arc<Analyses>,
    modele: Arc<Modele>,
    outils: Arc<outils::Outils>,
    menage: Arc<Menage>,
    corbeille: Option<Corbeille>,
    coffre: Option<Box<dyn Coffre>>,
    navigateur: Option<Navigateur>,
    /// La copie de Metricool, une écriture à la fois. Pris avant `etat`.
    metricool: Mutex<()>,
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
        exemple::reprendre(&lieux.donnees, &mut reglages, &journal);
        let etat = Etat { ferme: false, autorisations: Default::default(), reglages, atelier: None, annonces: Vec::new() };
        let annonces = Arc::new(Annonces::default());
        let travaux = Arc::new(Travaux::new(Arc::clone(&annonces), Arc::clone(&journal)));
        let medias = Arc::new(Medias::new(&lieux.donnees, programmes, Arc::clone(&travaux), Arc::clone(&annonces)));
        let modele = Arc::new(Modele::new(ModeleAttendu::default(), &lieux.donnees, Arc::clone(&medias), Arc::clone(&annonces)));
        let envois = Arc::new(Envois::new(Arc::clone(&annonces), Duration::from_secs(ENVOI_S)));
        Ok(Self { lieux, version_appli: version_appli.into(), journal, etat: Arc::new(Mutex::new(etat)), exemple: Mutex::default(), annonces, travaux, medias, analyses: Arc::default(), modele, outils: Arc::default(), relecture: Default::default(), menage: Arc::default(), corbeille: None, coffre: None, navigateur: None, metricool: Mutex::default(), envois, reseau: None, porte_ia: Default::default(), versions: Default::default(), installateur: None })
    }

    /// Un autre modèle que celui de Régie : minuscule, pour les essais et le banc. Aucune action ne le permet.
    pub fn avec_modele(mut self, attendu: ModeleAttendu) -> Self {
        self.modele = Arc::new(Modele::new(attendu, &self.lieux.donnees, Arc::clone(&self.medias), Arc::clone(&self.annonces)));
        self
    }

    /// Sans elle, Régie refuse de jeter : elle n'efface jamais à la place.
    pub fn avec_corbeille(mut self, corbeille: Corbeille) -> Self {
        self.corbeille = Some(corbeille);
        self
    }

    /// Sans lui, Régie ne se connecte ni à Fewchat ni à Metricool : elle n'écrit jamais une clé dans un fichier.
    pub fn avec_coffre(mut self, coffre: Box<dyn Coffre>) -> Self {
        self.coffre = Some(coffre);
        self
    }

    /// Celui de l'utilisateur. Sans lui, Régie ne se connecte pas à Metricool.
    pub fn avec_navigateur(mut self, navigateur: Navigateur) -> Self {
        self.navigateur = Some(navigateur);
        self
    }

    /// Sans lui, Régie refuse d'ouvrir la page du téléphone.
    pub fn avec_reseau(mut self, reseau: AdresseLocale) -> Self {
        self.reseau = Some(Arc::new(reseau));
        self
    }

    /// Le programme de Régie, que l'IA lance avec `--ia`. Sans lui, la porte ne s'ouvre pas.
    pub fn avec_programme_ia(mut self, programme: PathBuf) -> Self {
        self.porte_ia.programme = Some(programme);
        self
    }

    /// Sans lui, Régie renvoie à la page de la nouvelle version.
    pub fn avec_installateur(mut self, installateur: Installateur) -> Self {
        self.installateur = Some(Arc::new(installateur));
        self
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
        let resultat = action.verifier().and_then(|()| aiguillage::aiguiller(self, action));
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
