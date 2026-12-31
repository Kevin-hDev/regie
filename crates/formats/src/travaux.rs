//! Les opérations longues, telles que les écrans les suivent.
use crate::Id;
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GenreTravail {
    Mesurer,
    CopieDeLecture,
    PreparerMontage,
    /// Des fichiers ajoutés à un montage : mesurés, copiés au besoin, puis inscrits.
    AjouterAuMontage,
    /// La vidéo fabriquée d'après un montage.
    Export,
    /// Des images d'un montage, pour une IA.
    ImagesMontage,
    /// Des fichiers venus d'ailleurs, copiés dans l'atelier.
    Copie,
    PoserMusique,
    Couverture,
    /// Le volume et les passages figés d'une vidéo.
    Analyser,
    Onde,
    /// Les images à regarder sous les boutons des réseaux.
    Planche,
    /// Les paroles d'une vidéo.
    Ecoute,
    /// Les sous-titres d'un montage, écrits d'après la voix.
    SousTitres,
    /// Le modèle qui écoute.
    Telechargement,
    /// Un fichier de la boîte à outils.
    Transformation,
    /// Doublons et gros fichiers oubliés.
    Menage,
    /// Des fichiers mis à la corbeille.
    Jeter,
    /// La page du téléphone, tant qu'elle est ouverte.
    Envoi,
    /// Claude Code, à qui Régie demande de la prendre.
    ClaudeCode,
    /// Les automations lues dans Fewchat.
    Automations,
    /// Fewchat cherché à l'adresse donnée, avant d'ouvrir une fenêtre dessus.
    ConnexionFewchat,
    /// La réponse de l'utilisateur attendue dans son navigateur.
    ConnexionMetricool,
    /// Les publications et les chiffres lus chez Metricool.
    Metricool,
    /// La nouvelle version de Régie, reçue puis installée.
    MiseAJour,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum EtatTravail {
    EnAttente,
    EnCours { part: f64 },
    Fini { adresse: Option<String> },
    Echec { message: String },
    Arrete,
}

/// Une opération longue : elle continue pendant qu'on change d'écran, et s'arrête d'un clic.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Travail {
    pub id: Id,
    pub genre: GenreTravail,
    pub video: Option<Id>,
    pub etat: EtatTravail,
    /// D'un export vers un dossier choisi : ce qu'est devenue la copie qui devait y aller.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub copie: Option<CopieExport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct CopieExport {
    /// Où est la copie sur l'ordinateur, à redonner comme `lieu` pour la montrer. Absent : elle n'a pas été faite.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub lieu: Option<String>,
    /// Ce qui a manqué, à dire à l'utilisateur.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub panne: Option<String>,
}
