//! Ce que seul l'ordinateur sait faire. La fenêtre le branche ; les essais et le banc en ont un faux.
use regie_formats::{Autorisation, Erreur};

pub trait Ordinateur: Send + Sync {
    /// Régie s'ouvre avec l'ordinateur.
    fn au_demarrage(&self) -> Result<bool, Erreur>;
    fn changer_au_demarrage(&self, oui: bool) -> Result<(), Erreur>;
    fn notifications(&self) -> Autorisation;
    /// Pose la question à l'utilisateur et rend la main sans attendre sa réponse : `notifications` la dira.
    fn demander_notifications(&self) -> Result<(), Erreur>;
}
