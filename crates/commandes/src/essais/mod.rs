//! Essais sans écran, dans des dossiers temporaires. « Un autre ordinateur » : le fichier changé à la main.
mod actions_recues;
mod adresses;
mod annulation;
mod atelier;
mod attaques;
mod auteur;
mod automations;
mod bibliotheque;
mod bibliotheque_ajout;
mod bibliotheque_arret;
mod bibliotheque_changer;
mod bibliotheque_dossier;
mod bibliotheque_forgee;
mod bibliotheque_preuves;
mod bibliotheque_voir;
mod charge;
mod collection;
mod conflits;
mod controle;
mod convertir;
mod copie;
mod coupures;
mod coupures_historique;
mod couverture;
mod couvertures;
mod creer_ailleurs;
mod creer_video;
mod dossier_de_sons;
mod dossier_des_nouvelles;
mod emplacement;
mod dates_du_futur;
mod detail;
mod entrees;
mod envoi;
mod envoi_fin;
mod exemple;
mod exemple_bibliotheque;
mod exemple_efface;
mod fabrique;
mod fabriquer_couverture;
mod fabriques;
#[cfg(unix)]
mod fewchat;
#[cfg(unix)]
mod flux;
mod historique;
mod idees;
mod legendes;
mod medias;
mod menage;
mod menage_jeter;
mod menage_proteges;
mod menage_restes;
#[cfg(unix)]
mod metricool;
#[cfg(unix)]
mod metricool_bornes;
#[cfg(unix)]
mod metricool_fiches;
#[cfg(unix)]
mod metricool_liens;
#[cfg(unix)]
mod metricool_morceaux;
#[cfg(unix)]
mod mise_a_jour;
mod montages;
mod musique;
mod nouvelles;
mod onde;
mod outils;
#[cfg(unix)]
mod outils_bornes;
mod outils_limites;
mod outils_recettes;
mod outils_refus;
mod parcours;
#[cfg(unix)]
mod paroles;
mod pesee;
#[cfg(unix)]
mod pieges;
mod places_ia;
pub(crate) mod plateau;
mod polices;
mod porte_ia;
mod pose;
mod pose_formats;
#[cfg(unix)]
mod pose_heure;
#[cfg(unix)]
mod pose_refus;
mod poser;
mod poser_pendant;
mod preferences;
mod prendre_sons;
mod recherche;
mod relecture;
mod relecture_seule;
mod retablir;
mod sauvegardes;
mod sauvegardes_retour;
mod sons_retires;
mod sons_trouves;
mod sorties;
mod sources;
mod sources_fabriques;
mod studio;
mod textes;
mod textes_rates;
mod travaux;
#[cfg(unix)]
mod versions;
mod videos;

use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::{maintenant, nouvel_id};
use crate::{Lieux, Programmes, Regie};
use regie_formats::{Action, Decoupe, Erreur, Etape, Fiche, Id, Reponse, Source, VERSION_FICHE};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

pub(super) struct Banc {
    pub dossier: TempDir,
    pub regie: Regie,
}

pub(super) fn ouvrir(dossier: &Path, ordinateur: &str) -> Regie {
    ouvrir_avec(dossier, ordinateur, Programmes::default())
}

pub(super) fn ouvrir_avec(dossier: &Path, ordinateur: &str, programmes: Programmes) -> Regie {
    let lieux = Lieux { donnees: dossier.join(ordinateur), personnel: dossier.join("perso") };
    Regie::ouvrir(lieux, programmes, "0.1.0").unwrap()
}

pub(super) fn action(valeur: Value) -> Action {
    serde_json::from_value(valeur).unwrap()
}

impl Banc {
    /// Une appli neuve, sans atelier.
    pub(super) fn nu() -> Self {
        let dossier = tempfile::tempdir().unwrap();
        fs::create_dir(dossier.path().join("perso")).unwrap();
        let regie = ouvrir(dossier.path(), "ordi");
        Self { dossier, regie }
    }

    /// Un atelier « Vidéo courte » et une source `s` vide.
    pub(super) fn pret() -> Self {
        let banc = Self::nu();
        let lieu = banc.autoriser("Regie");
        banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" }));
        banc.poser_source("s", "videos");
        banc
    }

    pub(super) fn chemin(&self, relatif: &str) -> PathBuf {
        dunce::canonicalize(self.dossier.path()).unwrap().join(relatif)
    }

    pub(super) fn autoriser(&self, relatif: &str) -> String {
        self.regie.autoriser(&[self.chemin(relatif)]).unwrap().remove(0)
    }

    pub(super) fn agir(&self, valeur: Value) -> Result<Reponse, Erreur> {
        self.regie.agir(action(valeur))
    }

    pub(super) fn ok(&self, valeur: Value) -> Reponse {
        self.agir(valeur.clone()).unwrap_or_else(|e| unreachable!("{valeur} : {e}"))
    }

    /// Ferme puis rouvre, comme après un redémarrage.
    pub(super) fn relancer(&mut self) {
        self.regie.fermer();
        self.regie = ouvrir(self.dossier.path(), "ordi");
        self.ok(json!({ "type": "demarrage" }));
    }

    pub(super) fn poser_source(&self, id: &str, relatif: &str) {
        let lieu = self.chemin(relatif);
        fs::create_dir_all(&lieu).unwrap();
        let id = Id::try_from(id.to_owned()).unwrap();
        let mut etat = self.regie.etat().unwrap();
        etat.reglages.sources.insert(id.clone(), lieu.to_str().unwrap().into());
        crate::reglages::ecrire_reglages(&self.regie.lieux.donnees, &etat.reglages).unwrap();
        let atelier = etat.atelier(&self.regie.lieux.donnees).unwrap();
        let mut fiche = atelier.fiche.clone();
        fiche.sources.push(Source { id, nom: relatif.into(), decoupe: Decoupe::Dossier, usage: Default::default(), ignores: Vec::new(), sons_retires: Vec::new() });
        inscrire(atelier, Entree::nouvelle("Source d'essai", None, Vec::new()), vec![Changement::Atelier(Box::new(fiche))]).unwrap();
    }

    /// Des fiches « à trier » dans la source `s`, chacune dans son sous-dossier. Sans entrée dans l'historique.
    pub(super) fn poser_fiches(&self, nombre: usize) -> Vec<Id> {
        let mut etat = self.regie.etat().unwrap();
        let atelier = etat.atelier(&self.regie.lieux.donnees).unwrap();
        (0..nombre)
            .map(|i| {
                let id = nouvel_id();
                let fiche = Fiche {
                    version: VERSION_FICHE, id: id.clone(), revision: 1, titre: format!("Vidéo {i}"), source: Id::try_from("s".to_owned()).unwrap(),
                    dossier: format!("v{i}"), pieces: Default::default(), ecartes: Default::default(), etape: Etape::ATrier, retours: Vec::new(), musique: Default::default(), legendes: Default::default(), controle: Default::default(), fabriques: Default::default(), lecons_vues: Default::default(), sorties: Default::default(), idee: None, accroche: None, hors_montages: None, creee_le: maintenant(), modifiee_le: maintenant(),
                };
                fs::create_dir_all(self.chemin(&format!("videos/v{i}"))).unwrap();
                fs::create_dir_all(atelier.racine.join("fiches")).unwrap();
                fs::write(atelier.racine.join(crate::fiches::chemin(&id)), serde_json::to_vec_pretty(&fiche).unwrap()).unwrap();
                atelier.fiches.par_id.insert(id.clone(), fiche);
                id
            })
            .collect()
    }

    pub(super) fn fichier_fiche(&self, id: &Id) -> PathBuf {
        self.chemin(&format!("Regie/Données de Régie/fiches/{id}.json"))
    }

    pub(super) fn fiche(&self, id: &Id) -> Fiche {
        serde_json::from_slice(&fs::read(self.fichier_fiche(id)).unwrap()).unwrap()
    }

    /// Ce que ferait un autre ordinateur : réécrire la fiche, révision augmentée.
    pub(super) fn ailleurs(&self, id: &Id, changer: impl FnOnce(&mut Fiche)) {
        let mut fiche = self.fiche(id);
        changer(&mut fiche);
        fiche.revision += 1;
        fs::write(self.fichier_fiche(id), serde_json::to_vec(&fiche).unwrap()).unwrap();
    }

    pub(super) fn retour(&self, id: &Id, texte: &str) -> Result<Reponse, Erreur> {
        self.agir(json!({ "type": "ajouter_retour", "video": id, "instant_s": 1.5, "texte": texte, "point": null }))
    }
}

/// Un élément quelconque, à compléter.
pub(crate) fn element_type() -> regie_formats::Element {
    bibliotheque::element("son")
}

pub(super) fn code(resultat: Result<Reponse, Erreur>) -> regie_formats::CodeErreur {
    match resultat {
        Ok(reponse) => unreachable!("accepté : {reponse:?}"),
        Err(e) => e.code,
    }
}
