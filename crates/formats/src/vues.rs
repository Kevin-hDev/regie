//! Ce que les écrans reçoivent. Calculé à la demande, jamais écrit sur le disque.
use crate::{Controle, Decoupe, Exigence, Fiche, FicheAtelier, GenreIdee, Id, ListeEtapes, Modele, MusiqueVue, Rayon, Role, SortieVue, UsageSource, OuNaissent};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SourceVue {
    pub id: Id,
    pub nom: String,
    pub decoupe: Decoupe,
    pub usage: UsageSource,
    /// L'emplacement à montrer, ou null si elle n'est pas sur cet ordinateur.
    pub lieu: Option<String>,
    /// Faux quand le disque est débranché.
    pub presente: bool,
    pub videos: u32,
    /// Ceux qui y ont été trouvés, déjà dans la bibliothèque ou non ; null tant que ce dossier n'est pas lu.
    pub sons: Option<u32>,
    pub nouvelles: OuNaissent,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct AtelierVu {
    pub fiche: FicheAtelier,
    /// Vrai pour l'atelier d'exemple.
    pub exemple: bool,
    pub lieu: String,
    pub sources: Vec<SourceVue>,
    pub sans_projet: OuNaissent,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ModeleVu {
    pub modele: Modele,
    pub liste: ListeEtapes,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Demarrage {
    pub version_appli: String,
    /// null au premier lancement, ou si l'atelier n'est plus à sa place.
    pub atelier: Option<AtelierVu>,
    /// L'emplacement noté mais introuvable, à montrer pour que l'utilisateur le désigne.
    pub atelier_perdu: Option<String>,
    /// Le dossier proposé pour un nouvel atelier. Déjà autorisé.
    pub propose: String,
    /// Les listes d'étapes toutes faites, dans l'ordre où les proposer.
    pub modeles: Vec<ModeleVu>,
    /// Fiches que l'appli n'a pas pu lire : mises de côté, jamais effacées.
    pub illisibles: Vec<String>,
    /// Copies « en conflit » laissées par iCloud, OneDrive ou Dropbox : montrées, jamais fusionnées toutes seules.
    pub conflits: Vec<String>,
    /// Où sont les fichiers que l'utilisateur avait mis dans l'exemple avant de le quitter. null s'il n'y en a jamais eu.
    pub exemple_garde: Option<String>,
    /// Pourquoi la dernière sauvegarde du jour n'a pas pu se faire. null dès qu'une autre réussit.
    pub sauvegarde_ratee: Option<String>,
    /// Quand une IA est revenue à une sauvegarde. null dès que l'utilisateur a ouvert leur liste.
    pub retour_ia: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EtatFichier {
    Present,
    /// La vidéo n'a pas encore de fichier.
    Aucun,
    Introuvable,
    SourceAbsente,
    /// Sa taille change encore, ou sa durée ne se lit pas : sans doute un export en cours.
    EnEcriture,
    /// Rangé par iCloud ou OneDrive, pas encore sur cet ordinateur : l'ouvrir lancerait son téléchargement.
    DansLeNuage,
}

/// Mesuré par FFprobe, gardé en cache, refait si le fichier change.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize, TS)]
#[ts(export)]
pub struct Mesures {
    pub duree_s: f64,
    /// null pour un son seul.
    pub largeur: Option<u32>,
    pub hauteur: Option<u32>,
    pub images_par_s: Option<f64>,
    pub codec_video: Option<String>,
    pub codec_son: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Manquant {
    pub quoi: Exigence,
    pub etape: Id,
    /// Vrai si c'est l'étape où est la vidéo ; faux si c'est pour une étape suivante.
    pub maintenant: bool,
}

/// Une ligne de la liste.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct VideoVue {
    pub id: Id,
    pub titre: String,
    pub source: Id,
    /// Relatif à la source, avec des « / » partout ; vide pour un fichier posé à sa racine.
    pub dossier: String,
    pub etape: crate::Etape,
    pub fichier: EtatFichier,
    /// null tant que rien n'est mesuré.
    pub mesures: Option<Mesures>,
    /// Adresse de média, ou null tant qu'elle n'est pas prête.
    pub affiche: Option<String>,
    pub retours_ouverts: u32,
    pub manque: Vec<Manquant>,
    pub sorties: Vec<SortieVue>,
    pub modifiee_le: String,
    /// Elle a un montage, lisible ou non.
    pub montage: bool,
    /// L'utilisateur l'a retirée de « Montages » : son montage est gardé, « Monter » l'y remet.
    pub hors_montages: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Genre {
    Video,
    Son,
    Image,
    Texte,
    Autre,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FichierVu {
    /// Relatif à la source : c'est ce qu'on redonne dans une action.
    pub chemin: String,
    pub nom: String,
    pub genre: Genre,
    pub octets: u64,
    pub modifie_le: String,
    pub role: Option<Role>,
    /// Adresse de média à mettre dans un lecteur ou une image ; null pour un texte ou un autre fichier.
    pub adresse: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct VideoDetail {
    pub vue: VideoVue,
    pub fiche: Fiche,
    pub fichiers: Vec<FichierVu>,
    /// Vrai si le dossier en a trop pour tout montrer.
    pub tronque: bool,
    pub musique: MusiqueVue,
    /// null pour une vidéo qui n'est pas en cours : rien n'y est mesuré ni compté.
    pub controle: Option<Controle>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct VersionTexte {
    pub id: Id,
    pub le: String,
    pub octets: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct TexteLu {
    pub contenu: String,
    /// À redonner en écrivant : c'est ce qui révèle qu'un autre programme a changé le fichier.
    pub empreinte: String,
    /// Faux si le fichier n'est ni en UTF-8 ni en UTF-16 : on le montre, on ne le réécrit pas.
    pub modifiable: bool,
    pub versions: Vec<VersionTexte>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum TexteEcrit {
    Ecrit { empreinte: String },
    /// Rien n'est écrit : les deux versions sont à montrer.
    ChangeAilleurs { sur_le_disque: String, empreinte: String },
}

/// Les vidéos d'abord, puis la bibliothèque.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Trouvaille {
    Video {
        video: Id,
        titre: String,
        /// null quand c'est le titre qui correspond, sinon le `chemin` du texte, tel que `FichierVu` et `lire_texte` le portent.
        fichier: Option<String>,
        extrait: String,
    },
    Element {
        element: Id,
        titre: String,
        rayon: Rayon,
        /// Ce qui correspond : son titre, son auteur ou une étiquette.
        extrait: String,
    },
    /// Une phrase dite dans une vidéo.
    Parole { video: Id, titre: String, instant_s: f64, extrait: String },
    /// `extrait` : ce qui correspond, sa phrase, ses notes ou une étiquette.
    Idee { idee: Id, genre: GenreIdee, phrase: String, extrait: String },
}

/// Une action de l'historique, faite ou annulée.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ActionPassee {
    pub id: Id,
    pub le: String,
    /// « Retour ajouté », « Étape changée pour 12 vidéos »…
    pub quoi: String,
    pub video: Option<Id>,
    pub par: crate::Auteur,
    /// Faux si la même chose a encore changé depuis : elle ne s'annule plus, et ne se rétablit plus.
    pub annulable: bool,
    /// Vrai tant qu'elle peut se rétablir. Une nouvelle action au même endroit fait oublier celles qui sont annulées.
    pub annulee: bool,
}

/// Ce que rend toute action qui a changé quelque chose.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Fait {
    /// À redonner à `annuler` ; null si rien n'a changé.
    pub action: Option<Id>,
}

/// Un fichier écrit là où l'utilisateur l'a demandé.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Exporte {
    pub nom: String,
}
