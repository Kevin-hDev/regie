use crate::{AjoutMontage, ChampElement, ChangementMontage, Chiffres, ChoixMusique, Cible, CleFewchat, Compte, Consigne, ContenuAutomation, Decoupe, DepartCouverture, Etape, EtatRetour, FormatExport, FormatSousTitres, GesteMontage, GesteMusique, Id, Langue, ListeEtapes, Modele, Note, Outil, Passage, Piste, Point, Preference, QualiteExport, Rayon, Reseau, Reste, Role, SonDesigne, Sujet, TailleExport, UsageSource, Verdict};
use regie_langues::LangueAppli;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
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
    /// Celui d'une vidéo, ou tout ensemble si `video` est null. La plus récente d'abord.
    Historique { video: Option<Id> },
    Travaux {},

    // L'atelier et les sources. `lieu` : un dossier choisi dans un dialogue, déposé, ou proposé par `demarrage`.
    /// Ouvre l'atelier s'il y en a un, sinon le crée dans un dossier vide ou absent.
    ChoisirAtelier { lieu: String, modele: Modele },
    /// L'atelier perdu, à sa nouvelle place. Refuse un dossier sans atelier, au lieu d'en créer un.
    RetrouverAtelier { lieu: String },
    /// Tout le dossier de Régie part dans `lieu`, sous le même nom. Sur le même disque seulement.
    DeplacerAtelier { lieu: String },
    /// Ouvre un petit atelier fabriqué, à part, pour essayer sans ses propres vidéos.
    EssayerExemple {},
    /// Efface l'exemple et revient à l'atelier d'avant, ou au premier lancement.
    QuitterExemple {},
    ExaminerSource { lieu: String, decoupe: Option<Decoupe> },
    AjouterSource {
        lieu: String,
        nom: String,
        decoupe: Decoupe,
        /// Les dossiers que l'utilisateur laisse dehors, relatifs à la source, avec tout ce qu'ils contiennent.
        #[serde(default)]
        ignores: Vec<String>,
        /// `sons` : rien n'y devient une vidéo, tout se retrouve dans `sons_trouves`.
        #[serde(default)]
        #[ts(as = "Option<UsageSource>", optional)]
        usage: UsageSource,
    },
    /// La même source, à un autre endroit de cet ordinateur.
    RetrouverSource { source: Id, lieu: String },
    /// Retire la source et ses fiches ; aucun fichier de l'utilisateur n'est touché.
    RetirerSource { source: Id },
    /// Le dossier où naissent les nouvelles vidéos du dossier `source` (null : celles sans projet). `lieu` null rend le
    /// choix d'origine : « Vidéos de Régie » dans le projet, « Mes vidéos » sans projet.
    ChoisirDossierDesNouvelles { source: Option<Id>, lieu: Option<String> },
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
    /// La forme du son d'un fichier, pour la dessiner. Lue par le moteur : dans un écran, une vidéo de plusieurs Go
    /// remplirait la mémoire.
    Onde { video: Id, chemin: String },

    // La bibliothèque
    Bibliotheque {},
    Element { element: Id },
    /// Copie des sons ou des images dans l'atelier. Un fichier déjà là est reconnu.
    AjouterElements { rayon: Rayon, lieux: Vec<String> },
    /// Les sons des dossiers reliés qui ne sont pas encore dans la bibliothèque, par pages de `SONS_PAGE` à partir de `depuis`.
    SonsTrouves {
        #[serde(default)]
        rayon: Option<Rayon>,
        #[serde(default)]
        recherche: String,
        #[serde(default)]
        depuis: u32,
    },
    /// Copie dans la bibliothèque des sons que `sons_trouves` a montrés. Les originaux ne bougent pas.
    PrendreSons { rayon: Rayon, sons: Vec<SonDesigne> },
    /// Sort des sons de `sons_trouves` sans toucher à leur fichier. Un `chemin` de sous-dossier les vise tous.
    RetirerSonsTrouves { sons: Vec<SonDesigne> },
    /// Remet tous les sons retirés de ce dossier.
    RendreSonsTrouves { source: Id },
    ModifierElement { element: Id, champ: ChampElement },
    /// Refusé tant qu'une vidéo s'en sert. Le fichier reste dans l'atelier : l'annulation le retrouve.
    RetirerElements { elements: Vec<Id> },
    AjouterPreuves { element: Id, lieux: Vec<String> },
    RetirerPreuve { element: Id, preuve: Id },
    /// Écrit dans le dossier `lieu` un `.zip` : la licence, les preuves, la source et les vidéos concernées.
    ExporterPreuves { element: Id, lieu: String },
    AjouterReclamation { element: Id, texte: String, video: Option<Id>, reseau: Option<Reseau> },
    ReglerReclamation { element: Id, reclamation: Id, reglee: bool },
    RetirerReclamation { element: Id, reclamation: Id },

    // La finition d'une vidéo
    /// `deja` : vide, sauf pour `deja_dedans`.
    ChoisirMusique { video: Id, choix: ChoixMusique, deja: BTreeSet<Id> },
    /// Toutes les pistes, telles qu'elles sont après le geste. Choisit `ici`, sauf si la vidéo a déjà sa musique : refusé.
    ChangerMusique { video: Id, pistes: Vec<Piste>, geste: GesteMusique },
    /// Fabrique la version finale à côté de la vidéo, à partir de celle qui n'a pas de musique.
    PoserMusique { video: Id },
    /// Fabrique `<nom>-couverture.jpg` et la désigne.
    FabriquerCouverture { video: Id, depart: DepartCouverture },
    /// Vide : ce réseau reprend la légende commune.
    EcrireLegende { video: Id, reseau: Reseau, texte: String },

    // Le contrôle avant publication
    /// Tous les comptes, tels qu'ils doivent être.
    ChangerComptes { comptes: Vec<Compte> },
    /// `compte` null : celui de l'atelier s'il n'y en a qu'un. `sans` : les réseaux de ce compte où elles ne sortent pas.
    Destiner { videos: Vec<Id>, compte: Option<Id>, sans: BTreeSet<Reseau> },
    /// `verdict` null : le point redevient ce que Régie en trouve. `pour` : celui du point tel qu'il était à l'écran ; un verdict sur autre chose est refusé.
    Juger { video: Id, sujet: Sujet, verdict: Option<Verdict>, pour: Option<String>, raison: Option<String> },
    /// Un passage figé fait exprès : il se marque encore, et ne compte plus.
    Vouloir { video: Id, passage: Passage, voulu: bool },
    /// Remesure l'image et le son, après un arrêt ou un échec.
    Analyser { video: Id },
    /// `PLANCHE_IMAGES` images de la vidéo, à regarder sous les boutons des réseaux.
    Planche { video: Id },

    // Les erreurs à ne plus refaire
    Lecons {},
    /// `lecon` null : une nouvelle.
    EcrireLecon { lecon: Option<Id>, consigne: Consigne },
    RetirerLecon { lecon: Id },

    // Les paroles
    Paroles { video: Id },
    /// `langue` null : celle que le programme reconnaît. Remplace les paroles d'avant, corrections comprises ; l'annulation les rend.
    Ecouter { video: Id, langue: Option<Langue> },
    /// `avant` : le texte tel qu'il était à l'écran ; autre chose à présent, et la correction est refusée. `texte` vide : la phrase s'en va.
    CorrigerPhrase { video: Id, phrase: Id, avant: String, texte: String },
    /// Écrit les sous-titres dans le dossier `lieu`, sans rien y remplacer.
    ExporterSousTitres { video: Id, format: FormatSousTitres, lieu: String },
    /// Ce que cet ordinateur a pour écouter.
    OutilEcoute {},
    /// Reprend là où un téléchargement s'est arrêté.
    TelechargerModele {},
    /// Le même modèle, déjà sur cet ordinateur : copié si c'est bien lui.
    ChoisirModele { lieu: String },
    /// Et ce qui en était déjà téléchargé. Les paroles restent.
    EffacerModele {},

    // Les sorties et leurs chiffres
    /// `le` null : ces sorties quittent le calendrier. Refusé pour un réseau où la vidéo est déjà en ligne.
    Planifier { video: Id, reseaux: BTreeSet<Reseau>, le: Option<String> },
    /// L'utilisateur dit qu'elle est en ligne sur ces réseaux, ou corrige sa date ou ses liens ; un lien vide n'est pas noté.
    /// `le` null : elle ne l'est pas ; refusé tant que des chiffres y sont notés. Ne change pas son étape.
    Constater { video: Id, le: Option<String>, liens: BTreeMap<Reseau, String> },
    /// `releve` null : un nouveau.
    NoterChiffres { video: Id, reseau: Reseau, releve: Option<Id>, le: String, chiffres: Chiffres },
    RetirerChiffres { video: Id, reseau: Reseau, releve: Id },
    /// Toutes les sorties en ligne, la plus récente d'abord.
    Chiffres {},

    // Metricool : lu, jamais changé
    Metricool {},
    /// Ouvre le navigateur de l'utilisateur, attend sa réponse, puis range la connexion dans le trousseau de l'ordinateur.
    ConnecterMetricool {},
    /// Quelques dizaines de secondes. Remplit le calendrier, les liens et les chiffres des vidéos reconnues.
    LireMetricool {},
    OublierMetricool {},
    /// À quelle vidéo correspond chaque publication ; null : à aucune, elle est mise de côté. Remplit aussitôt les fiches.
    RelierPublications { choix: BTreeMap<String, Option<Id>> },
    /// Celles mises de côté reviennent à relier.
    RevoirPublications {},

    // Les idées et les accroches
    Idees {},
    /// `idee` null : une nouvelle.
    EcrireIdee { idee: Option<Id>, note: Note },
    RetirerIdees { idees: Vec<Id> },

    // Ce que les IA demandent à l'utilisateur
    Questions {},
    PoserQuestion {
        texte: String,
        video: Option<Id>,
        /// Des réponses toutes prêtes.
        #[serde(default)]
        choix: Vec<String>,
    },
    RepondreQuestion { question: Id, reponse: String },
    RetirerQuestions { questions: Vec<Id> },

    // Les automations : montrées, jamais créées, changées ni coupées dans leur outil
    Automations {},
    /// `automation` null : une nouvelle, ou celle du même outil, du même compte et du même nom.
    NoterAutomation { automation: Option<Id>, contenu: ContenuAutomation },
    /// Les retire de Régie seulement.
    RetirerAutomations { automations: Vec<Id> },
    /// Lit Fewchat, puis garde l'adresse, et la clé dans le trousseau de l'ordinateur.
    ConnecterFewchat { adresse: String, cle: CleFewchat },
    /// Quelques secondes : une page par automation.
    LireFewchat {},
    OublierFewchat {},

    /// D'où vient cette vidéo ; null : de nulle part.
    Rattacher { video: Id, idee: Option<Id>, accroche: Option<Id> },
    /// Une vidéo sans image, à la première étape de `liste`, dans un dossier à son nom ; l'accroche y ouvre son script.
    /// `source` : l'une de celles où chaque sous-dossier est une vidéo ; null, « Mes vidéos » dans l'atelier.
    /// `lieu` : un dossier précis à l'intérieur de l'une d'elles. `places` : y mettre aussi les six sous-dossiers de Régie, qui y sont
    /// toujours dans l'atelier.
    CreerVideo {
        titre: String,
        liste: Id,
        idee: Option<Id>,
        accroche: Option<Id>,
        source: Option<Id>,
        #[serde(default)]
        lieu: Option<String>,
        #[serde(default)]
        places: bool,
        /// Avec un montage vide, prêt à recevoir des fichiers.
        #[serde(default)]
        #[ts(as = "Option<bool>", optional)]
        montage: bool,
    },
    /// Une autre vidéo, « Titre (copie) », à la première étape : le script, les légendes, le montage et les fichiers de son dossier
    /// dont il se sert. La version finale, la couverture, les sorties et les retours restent à la première.
    DupliquerVideo { video: Id },

    // Le montage
    /// La vidéo devient le premier plan, et la musique posée par Régie passe dans le montage. Ses fichiers ne bougent pas.
    Monter { video: Id },
    /// Elles quittent la page « Montages » et gardent leur montage : `Monter`, ou un changement au montage, les y remet.
    RetirerMontages { videos: Vec<Id> },
    LireMontage { video: Id },
    /// Tous ou aucun. `revision` : celle qu'on a lue ; dépassée, l'action est refusée. `aimant` : les sons suivent leur image.
    ChangerMontage { video: Id, revision: u64, geste: GesteMontage, aimant: bool, changements: Vec<ChangementMontage> },
    /// Un montage qui ne se lit plus : celui de la dernière sauvegarde, sinon il repart de la vidéo. Le cassé reste à côté.
    ReprendreMontage { video: Id },
    /// Fait ce qui manque pour le lire : copies légères, sons, vignettes, puis copies pleine taille. Un seul par montage.
    PreparerMontage { video: Id },
    /// Ajoute des fichiers au montage. Hors des dossiers de Régie, copiés à côté de la vidéo si `copier`, refusés sinon.
    /// `a_s` : posés à cet instant ; sinon seulement rangés dans le montage. `remplace` : ce média retrouve son fichier.
    AjouterAuMontage { video: Id, ajouts: Vec<AjoutMontage>, copier: bool, a_s: Option<f64>, remplace: Option<Id> },
    /// Écoute les plans et les voix du montage, et en fait ses sous-titres. Ceux d'avant s'en vont, sauf, si `garder_corrigees`, les
    /// phrases que l'utilisateur a corrigées.
    EcrireSousTitres { video: Id, garder_corrigees: bool },
    /// Fabrique la vidéo telle que le montage la montre, à côté de celle de départ. Un seul export à la fois, et la fenêtre de
    /// Régie reste ouverte : c'est elle qui dessine les images. `nom` : sans extension, « -finale » s'y ajoute. `srt` : ses
    /// sous-titres aussi, dans un fichier du même nom à côté d'elle, si le montage en a. `format` : `m4a` ou `wav` n'écrit que le
    /// son, sous « -son », sans la fenêtre ; `taille`, `images_par_s`, `qualite` et `srt` ne servent alors à rien. `dossier` : en
    /// plus, une copie (et son `.srt`) dans ce dossier choisi par l'utilisateur, sans rien y remplacer.
    ExporterMontage {
        video: Id,
        nom: String,
        taille: TailleExport,
        images_par_s: u32,
        qualite: QualiteExport,
        #[serde(default)]
        #[ts(as = "Option<bool>", optional)]
        srt: bool,
        #[serde(default)]
        #[ts(as = "Option<FormatExport>", optional)]
        format: FormatExport,
        #[serde(default)]
        #[ts(optional)]
        dossier: Option<String>,
    },
    /// La fenêtre se met à dessiner, depuis la première image. `secours` : elle enverra des images entières, que FFmpeg codera.
    CommencerExport { travail: Id, secours: bool },
    /// Toutes les images sont parties, ou `panne` dit pourquoi elles s'arrêtent là.
    FinirExport { travail: Id, images: u32, panne: Option<String> },
    /// Le micro va s'ouvrir. Une seule prise à la fois : la précédente, si elle attend encore, est abandonnée.
    CommencerPrise { video: Id },
    /// Tout est envoyé : la prise entre en « Voix » dans la bibliothèque, et se pose à `a_s`. `remplace` : le son du montage dont
    /// elle prend la place ; son fichier reste. Raté ou arrêté, on recommence avec la même prise, ou on l'abandonne.
    FinirPrise { prise: Id, video: Id, a_s: f64, remplace: Option<Id> },
    AbandonnerPrise { prise: Id },
    LireBruitagesLivres {},
    LirePolices {},
    /// Copie ce fichier chez Régie. Déjà là, sous un autre nom même, elle n'est pas copiée deux fois.
    AjouterPolice { lieu: String },
    RetirerPolice { cle: Id },

    // La boîte à outils
    ExaminerFichier { fichier: Cible },
    /// Un travail par fichier, l'un après l'autre. Les fichiers de départ ne changent pas.
    Transformer { fichiers: Vec<Cible>, outil: Outil },
    /// Celles demandées depuis l'ouverture de Régie, la plus récente d'abord.
    Transformations {},

    // Le ménage du disque
    /// Regarde toutes les sources ; `menage` en montre ensuite le bilan.
    ChercherMenage {},
    Menage {},
    /// Des fichiers du dernier bilan, vers la corbeille de l'ordinateur. L'un refusé n'empêche pas les autres.
    Jeter { fichiers: Vec<Cible> },
    ViderReste { reste: Reste },

    // L'envoi au téléphone
    /// Ouvre une page sur le Wi-Fi, à la place de celle qui l'était. `legende_de` : la légende de cette vidéo part aussi.
    OuvrirEnvoi { fichiers: Vec<Cible>, legende_de: Option<Id> },
    Envoi {},
    FermerEnvoi {},

    // La porte des IA
    PorteIa {},
    OuvrirPorteIa { ouverte: bool },
    /// Demandé à Claude Code lui-même : une demi-seconde environ.
    ClaudeCode {},
    /// Lui donne le skill de Régie et ses outils, ou les lui retire.
    BrancherClaude { branche: bool },

    // La langue des menus et des messages, pas celle des vidéos
    Langue {},
    /// « fr », « en », « es », « it », « ru » ou « zh-Hant ». La fenêtre se recharge aussitôt : à la demande de l'utilisateur seulement.
    ChangerLangue { langue: LangueAppli },

    // Les habitudes de l'utilisateur sur cet ordinateur
    /// À lire avant d'écouter une vidéo ou de lui donner une date : elles disent la langue parlée et les réglages choisis.
    Preferences {},
    ChangerPreference { preference: Preference },
    /// L'ordinateur ouvrira Régie quand il s'allume, ou plus.
    OuvrirAuDemarrage { oui: bool },
    /// Fait apparaître la question de l'ordinateur, s'il ne l'a pas encore posée.
    DemanderNotifications {},

    // Les sauvegardes des données de Régie, sur cet ordinateur : textes, retours, dates, idées. Pas les vidéos.
    Sauvegardes {},
    /// Régie en fait déjà une par jour : à demander avant un grand changement. Les plus anciennes demandées partent.
    Sauvegarder {},
    /// Remet tout comme ce jour-là. L'état d'avant est sauvegardé d'abord : y revenir annule. À la demande de l'utilisateur seulement.
    RevenirASauvegarde { nom: String },

    // Les versions de Régie
    Version {},
    ChercherVersions { oui: bool },
    /// Demande tout de suite à GitHub s'il y a une nouvelle version, et attend sa réponse. Régie le fait déjà seule, une fois par heure.
    DemanderVersion {},
    /// Télécharge et vérifie la nouvelle version, attend la fin des autres travaux, puis Régie se ferme, se met à jour et se rouvre.
    MettreAJour {},

    ArreterTravail { travail: Id },
    /// La dernière action pas encore annulée si `action` est null.
    Annuler { action: Option<Id> },
    /// Refait une action annulée ; la dernière annulée si `action` est null.
    Retablir { action: Option<Id> },
    /// Annule ou rétablit ce qu'il faut pour que cette vidéo soit comme juste après `action` ; null : avant la plus ancienne.
    RevenirA { video: Id, action: Option<Id> },
}
