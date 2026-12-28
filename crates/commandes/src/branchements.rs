//! Ce que le programme qui porte Régie lui prête : la corbeille, le coffre, le navigateur, l'ordinateur. Rien n'est obligatoire.
use crate::{AdresseLocale, Coffre, Corbeille, Installateur, Modele, ModeleAttendu, Navigateur, Ordinateur, Regie};
use std::path::PathBuf;
use std::sync::Arc;

impl Regie {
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

    /// Sans lui, Régie ne prévient pas et ne s'ouvre pas avec l'ordinateur ; les réglages le disent.
    pub fn avec_ordinateur(mut self, ordinateur: Arc<dyn Ordinateur>) -> Self {
        self.ordinateur = Some(ordinateur);
        self
    }
}
