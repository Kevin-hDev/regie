use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CodeErreur {
    /// La demande est mal faite : l'écran a un défaut, ou quelqu'un essaie autre chose.
    DemandeInvalide,
    /// Un chemin hors de l'atelier et des sources, ou un dossier que personne n'a choisi.
    HorsLimites,
    PasDAtelier,
    Introuvable,
    SourceAbsente,
    /// Un autre ordinateur ou une autre appli a changé la même chose.
    ChangeAilleurs,
    /// L'atelier est tenu par une autre fenêtre.
    Occupe,
    /// Une limite de l'appli est atteinte.
    Plein,
    FichierIllisible,
    ProgrammeAbsent,
    Arrete,
    Disque,
    Interne,
}

/// Ce que l'utilisateur lit : pourquoi, et quoi faire. Le détail technique va au journal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Erreur {
    pub code: CodeErreur,
    pub message: String,
    pub reessayable: bool,
}

impl Erreur {
    pub fn new(code: CodeErreur, message: impl Into<String>) -> Self {
        let reessayable = matches!(code, CodeErreur::Occupe | CodeErreur::Disque | CodeErreur::SourceAbsente);
        Self { code, message: message.into(), reessayable }
    }
}

impl std::fmt::Display for Erreur {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} : {}", self.code, self.message)
    }
}

impl std::error::Error for Erreur {}
