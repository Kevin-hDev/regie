//! Tout ce que fait Régie, sans Tauri ni écran. La fenêtre, le banc et la porte des IA passent par `Regie::agir`.
mod aiguillage;
mod atelier;
mod autorisations;
mod chemins;
mod demarrage;
mod ecriture;
mod erreurs;
mod etapes;
mod etat;
mod fiches;
mod fusion;
mod historique;
mod horloge;
mod journal;
mod reglages;
mod reperes;
mod retours;
mod textes;
mod verrou;
mod videos;

#[cfg(test)]
mod essais;

use etat::Etat;
use journal::{Journal, Ligne};
use regie_formats::{Action, CodeErreur, Erreur, Evenement, Id, Reponse};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

pub struct Lieux {
    /// Réglages de l'ordinateur, cache et journal.
    pub donnees: PathBuf,
    /// Où proposer le premier atelier.
    pub personnel: PathBuf,
}

pub struct Programmes {
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
}

type Oreille = Arc<dyn Fn(Evenement) + Send + Sync>;

pub struct Regie {
    lieux: Lieux,
    version_appli: String,
    journal: Journal,
    // ponytail: un seul verrou, les actions passent une par une ; les travaux longs vivront hors de lui.
    etat: Mutex<Etat>,
    oreille: Mutex<Option<Oreille>>,
}

impl Regie {
    /// L'atelier noté n'est ouvert qu'à la première demande : `demarrage` peut ainsi dire qu'il est occupé.
    pub fn ouvrir(lieux: Lieux, programmes: Programmes, version_appli: &str) -> Result<Self, Erreur> {
        // ponytail: personne ne lance encore de programme ; la tâche des médias les gardera.
        let Programmes { ffmpeg: _, ffprobe: _ } = programmes;
        std::fs::create_dir_all(&lieux.donnees).map_err(erreurs::disque)?;
        let (reglages, mis_de_cote) = reglages::lire(&lieux.donnees)?;
        let journal = Journal::new(&lieux.donnees);
        if mis_de_cote {
            journal.noter(Ligne { op: &horloge::nouvel_id(), evenement: "reglages_illisibles", action: None, detail: None });
        }
        let etat = Etat { ferme: false, autorisations: Default::default(), reglages, atelier: None, annonces: Vec::new() };
        Ok(Self { lieux, version_appli: version_appli.into(), journal, etat: Mutex::new(etat), oreille: Mutex::new(None) })
    }

    fn etat(&self) -> Result<MutexGuard<'_, Etat>, Erreur> {
        let etat = self.etat.lock().unwrap_or_else(|e| e.into_inner());
        if etat.ferme {
            return Err(erreurs::refus(CodeErreur::Arrete, "Régie est en train de se fermer. Relance-la."));
        }
        Ok(etat)
    }

    /// Vérifie la demande, l'exécute, rend la réponse qui porte le même nom.
    pub fn agir(&self, action: Action) -> Result<Reponse, Erreur> {
        let op = horloge::nouvel_id();
        let nom = nom_de(&action);
        self.journal.noter(Ligne { op: &op, evenement: "debut", action: Some(&nom), detail: None });
        erreurs::detail();
        let resultat = action.verifier().and_then(|()| {
            let mut etat = self.etat()?;
            aiguillage::aiguiller(&mut etat, &self.lieux, &self.version_appli, action)
        });
        let (evenement, detail) = match &resultat {
            Ok(_) => ("fin", None),
            Err(e) => ("echec", Some(format!("{:?} {:?}", e.code, erreurs::detail()))),
        };
        self.journal.noter(Ligne { op: &op, evenement, action: Some(&nom), detail });
        self.diffuser();
        resultat
    }

    fn diffuser(&self) {
        let annonces = std::mem::take(&mut self.etat.lock().unwrap_or_else(|e| e.into_inner()).annonces);
        // Cloné hors du verrou : une oreille peut rappeler `agir`.
        let oreille = self.oreille.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(oreille) = oreille {
            annonces.into_iter().for_each(|a| oreille(a));
        }
    }

    /// Un dossier ou des fichiers que l'utilisateur vient de choisir ou de déposer. Rend les `lieu` à redonner dans une action.
    pub fn autoriser(&self, lieux: &[PathBuf]) -> Result<Vec<String>, Erreur> {
        self.etat()?.autorisations.ajouter(lieux)
    }

    /// Le fichier derrière une adresse de média, ou un refus.
    pub fn media(&self, _adresse: &str) -> Result<PathBuf, Erreur> {
        // ponytail: aucune adresse n'est encore fabriquée, donc toute adresse est inventée ; la tâche des médias tiendra le registre.
        Err(erreurs::refus(CodeErreur::Introuvable, "Ce média n'est plus disponible. Rouvre la vidéo."))
    }

    /// Le chemin réel d'un fichier d'une vidéo, pour le montrer ou le glisser dehors.
    pub fn fichier(&self, video: &Id, chemin: &str) -> Result<PathBuf, Erreur> {
        let mut etat = self.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&self.lieux.donnees)?;
        sources.fichier(atelier.video(video)?, chemin)
    }

    /// Une seule oreille : la dernière posée.
    pub fn ecouter(&self, oreille: Box<dyn Fn(Evenement) + Send + Sync>) {
        *self.oreille.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::from(oreille));
    }

    /// Rend le verrou. La tâche des travaux y ajoutera leur arrêt.
    pub fn fermer(&self) {
        let mut etat = self.etat.lock().unwrap_or_else(|e| e.into_inner());
        etat.ferme = true;
        etat.atelier = None;
    }
}

/// Le seul morceau d'une demande qui va au journal : son nom.
fn nom_de(action: &Action) -> String {
    struct Nom(String);
    impl std::fmt::Write for Nom {
        fn write_str(&mut self, morceau: &str) -> std::fmt::Result {
            if morceau.starts_with(' ') {
                return Err(std::fmt::Error);
            }
            self.0.push_str(morceau);
            Ok(())
        }
    }
    let mut nom = Nom(String::new());
    // L'« erreur » rendue ici est l'arrêt voulu après le nom, avant de mettre en forme un texte de 20 Mo.
    let _arret = std::fmt::Write::write_fmt(&mut nom, format_args!("{action:?}"));
    nom.0
}
