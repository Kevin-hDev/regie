//! Ce que les écrans reçoivent. Calculé à la demande, jamais écrit sur le disque.
use crate::{Decoupe, Exigence, Fiche, FicheAtelier, Id, ListeEtapes, Modele, Role};
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SourceVue {
    pub id: Id,
    pub nom: String,
    pub decoupe: Decoupe,
    /// L'emplacement à montrer, ou null si elle n'est pas sur cet ordinateur.
    pub lieu: Option<String>,
    /// Faux quand le disque est débranché.
    pub presente: bool,
    pub videos: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct AtelierVu {
    pub fiche: FicheAtelier,
    /// Vrai pour l'atelier d'exemple.
    pub exemple: bool,
    pub lieu: String,
    pub sources: Vec<SourceVue>,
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
    pub etape: crate::Etape,
    pub fichier: EtatFichier,
    /// null tant que rien n'est mesuré.
    pub mesures: Option<Mesures>,
    /// Adresse de média, ou null tant qu'elle n'est pas prête.
    pub affiche: Option<String>,
    pub retours_ouverts: u32,
    pub manque: Vec<Manquant>,
    pub modifiee_le: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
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

/// Une vidéo trouvée dans un dossier, avant que rien ne soit enregistré.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct VideoProposee {
    pub titre: String,
    pub dossier: String,
    /// Pour l'écran : chemins relatifs au dossier de la vidéo, ou à la source quand une vidéo est un fichier.
    pub pieces: BTreeMap<Role, String>,
    pub fichiers: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Proposition {
    pub nom: String,
    pub lieu: String,
    /// La façon de lire retenue, d'office ou par l'utilisateur.
    pub decoupe: Decoupe,
    pub videos: Vec<VideoProposee>,
    /// Vidéos et sons laissés de côté avec cette façon de lire.
    pub laisses: u32,
    pub tronque: bool,
}

/// Où tombe un fichier déposé sur la fenêtre.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Depot {
    /// Déjà dans une source. La vidéo est null si elle n'a pas encore de fiche.
    Connu { nom: String, video: Option<Id> },
    Dossier { nom: String, lieu: String },
    /// `dossier` : le lieu de celui qui contient le fichier, prêt à être examiné puis ajouté.
    Ailleurs { nom: String, lieu: String, dossier: String, genre: Genre },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Bilan {
    pub ajoutees: u32,
    pub retrouvees: u32,
    pub introuvables: u32,
    pub sources_absentes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Trouvaille {
    pub video: Id,
    pub titre: String,
    /// null quand c'est le titre qui correspond, sinon le `chemin` du texte, tel que `FichierVu` et `lire_texte` le portent.
    pub fichier: Option<String>,
    pub extrait: String,
}

/// Une action qu'on peut encore annuler.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ActionPassee {
    pub id: Id,
    pub le: String,
    /// « Retour ajouté », « Étape changée pour 12 vidéos »…
    pub quoi: String,
    pub video: Option<Id>,
    pub par: crate::Auteur,
    /// Faux si la même chose a encore changé depuis.
    pub annulable: bool,
}

/// Ce que rend toute action qui a changé quelque chose.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Fait {
    /// À redonner à `annuler` ; null si rien n'a changé.
    pub action: Option<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GenreTravail {
    Mesurer,
    CopieDeLecture,
    /// Des fichiers venus d'ailleurs, copiés dans l'atelier.
    Copie,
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
}
