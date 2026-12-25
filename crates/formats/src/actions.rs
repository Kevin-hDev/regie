use crate::{Decoupe, EtatRetour, Etape, Id, ListeEtapes, Modele, Point, Role};
use serde::Deserialize;
use ts_rs::TS;

/// Tout ce qu'on peut demander à Régie. Rien d'autre n'existe : un nom inconnu ou un champ en trop est refusé.
/// Une action sans détail s'écrit `Nom {}` : dans une variante nue, serde laisse passer un champ en trop.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Action {
    // Lire
    Demarrage {},
    Videos {},
    Video { video: Id },
    LireTexte { video: Id, chemin: String },
    LireVersion { video: Id, chemin: String, version: Id },
    Rechercher { texte: String },
    Historique {},
    Travaux {},

    // L'atelier et les sources. `lieu` : un dossier choisi dans un dialogue, déposé, ou proposé par `demarrage`.
    /// Ouvre l'atelier s'il y en a un, sinon le crée dans un dossier vide ou absent.
    ChoisirAtelier { lieu: String, modele: Modele },
    /// L'atelier perdu, à sa nouvelle place. Refuse un dossier sans atelier, au lieu d'en créer un.
    RetrouverAtelier { lieu: String },
    /// Ouvre un petit atelier fabriqué, à part, pour essayer sans ses propres vidéos.
    EssayerExemple {},
    /// Efface l'exemple et revient à l'atelier d'avant, ou au premier lancement.
    QuitterExemple {},
    ExaminerSource { lieu: String, decoupe: Option<Decoupe> },
    AjouterSource { lieu: String, nom: String, decoupe: Decoupe },
    /// La même source, à un autre endroit de cet ordinateur.
    RetrouverSource { source: Id, lieu: String },
    /// Retire la source et ses fiches ; aucun fichier de l'utilisateur n'est touché.
    RetirerSource { source: Id },
    /// Regarde ce qui a bougé dans les dossiers.
    RelireSources {},
    ExaminerDepot { lieux: Vec<String> },
    /// Copie des fichiers venus d'ailleurs dans `Videos/`, une vidéo par fichier.
    CopierDansAtelier { lieux: Vec<String> },
    ChangerListes { listes: Vec<ListeEtapes> },

    // Les vidéos
    Classer { videos: Vec<Id>, etape: Etape },
    Renommer { video: Id, titre: String },
    /// `chemin` null : ce rôle n'a plus de fichier. Sauf « à regarder » d'une vidéo faite d'un sous-dossier : le choix
    /// est rendu à Régie, qui reprend tout de suite le fichier qu'elle y reconnaît.
    Designer { video: Id, role: Role, chemin: Option<String> },
    /// Retire les fiches ; les fichiers restent.
    RetirerVideos { videos: Vec<Id> },

    AjouterRetour { video: Id, instant_s: f64, texte: String, point: Option<Point> },
    ModifierRetour { video: Id, retour: Id, texte: Option<String>, etat: Option<EtatRetour>, reponse: Option<String> },
    RetirerRetour { video: Id, retour: Id },

    /// `empreinte` : celle de `lire_texte`.
    EcrireTexte { video: Id, chemin: String, contenu: String, empreinte: String },
    CreerTexte { video: Id, nom: String, role: Option<Role> },

    /// Prépare une copie que le lecteur sait lire, quand il refuse l'original.
    PreparerLecture { video: Id, chemin: String },
    ArreterTravail { travail: Id },
    /// La dernière action si `action` est null.
    Annuler { action: Option<Id> },
}
