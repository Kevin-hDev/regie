//! Où dort un mot de passe : le trousseau de l'ordinateur, donné par l'appli. Jamais un fichier de Régie.

/// Ce que Régie y range, et rien d'autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Secret {
    Fewchat,
    /// L'un des morceaux de la connexion à Metricool : entière, elle dépasse ce qu'un trousseau garde sous un nom.
    Metricool(u8),
}

impl Secret {
    /// Un nom par secret. Changé, il laisserait l'ancien derrière lui.
    pub fn nom(self) -> String {
        match self {
            Self::Fewchat => "fewchat".into(),
            Self::Metricool(rang) => format!("metricool-{rang}"),
        }
    }

    /// Ce que l'utilisateur lit dans son trousseau.
    pub fn service(self) -> &'static str {
        match self {
            Self::Fewchat => "Fewchat",
            Self::Metricool(_) => "Metricool",
        }
    }
}

pub trait Coffre: Send + Sync {
    fn garder(&self, quoi: Secret, secret: &str) -> Result<(), PanneCoffre>;
    /// None : il n'y est pas.
    fn lire(&self, quoi: Secret) -> Result<Option<String>, PanneCoffre>;
    /// Déjà parti n'est pas une panne.
    fn oublier(&self, quoi: Secret) -> Result<(), PanneCoffre>;
}

/// Refusé par l'ordinateur ou par l'utilisateur.
#[derive(Debug)]
pub struct PanneCoffre;
