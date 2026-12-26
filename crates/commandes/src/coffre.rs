//! Où dort un mot de passe : le trousseau de l'ordinateur, donné par l'appli. Jamais un fichier de Régie.

/// Le mot de passe de Fewchat, et lui seul.
pub trait Coffre: Send + Sync {
    fn garder(&self, secret: &str) -> Result<(), PanneCoffre>;
    /// None : il n'y est pas.
    fn lire(&self) -> Result<Option<String>, PanneCoffre>;
    /// Déjà parti n'est pas une panne.
    fn oublier(&self) -> Result<(), PanneCoffre>;
}

/// Refusé par l'ordinateur ou par l'utilisateur.
#[derive(Debug)]
pub struct PanneCoffre;
