# Architecture

Régie suit des vidéos du tournage à la publication. Tout reste sur l'ordinateur de l'utilisateur, dans des fichiers simples.

## Les morceaux

```
crates/formats/     les données et la liste fermée des actions ; ne touche ni au disque, ni à l'écran
crates/commandes/   tout ce que fait l'appli, sans Tauri ni écran
crates/telephone/   la page de l'envoi au téléphone, son serveur et le code à scanner ; ne connaît ni l'atelier, ni les actions
crates/ia/          le branchement qu'une IA lance (`--ia`) : traduit sa norme, MCP, en demandes à Régie ouverte ; ne garde rien
crates/appli/       la fenêtre Tauri : fait passer les actions, sert les médias, ouvre les dialogues
crates/banc/        jamais livré : les vraies commandes derrière une adresse locale, pour essayer les écrans dans un navigateur
ecrans/             React ; plateforme/ est la seule porte vers le reste
ecrans/plateforme/contrat/   types et limites, fabriqués avec `cargo test -p regie-formats` ; ne se modifie pas à la main
essais/             Playwright, contre le banc
exemple/            les vidéos, les sons et l'image de l'exemple, embarqués dans l'appli ; se refont avec `node verifs/fabriquer-exemple.mjs`
verifs/             contrôles du dépôt, et `licences.mjs` qui relève à la construction les licences livrées
```

Les dépendances vont dans un seul sens : écrans → appli → commandes → formats. `ia` ne dépend que de `formats`, et `appli` seule s'en sert. *Une IA branchée n'ouvre jamais l'atelier elle-même : elle demande à Régie.*

## Une seule porte

```rust
pub struct Lieux {
    /// Réglages de l'ordinateur, cache et journal.
    pub donnees: PathBuf,
    /// Où proposer le premier atelier.
    pub personnel: PathBuf,
}
/// Un programme absent se nomme dans le refus de ce qui en a besoin.
pub struct Programmes { pub ffmpeg: Option<PathBuf>, pub ffprobe: Option<PathBuf>, pub whisper: Option<PathBuf>, pub curl: Option<PathBuf> }

impl Regie {
    pub fn ouvrir(lieux: Lieux, programmes: Programmes, version_appli: &str) -> Result<Self, Erreur>;
    /// Un modèle d'écoute minuscule, pour les essais et le banc. Aucune action ne le permet.
    pub fn avec_modele(self, attendu: ModeleAttendu) -> Self;
    /// Où trouver l'adresse privée de cet ordinateur. Sans lui, la page du téléphone ne s'ouvre pas.
    pub fn avec_reseau(self, reseau: AdresseLocale) -> Self;
    /// Le programme qu'une IA lancera avec `--ia`. Sans lui, la porte des IA ne s'ouvre pas.
    pub fn avec_programme_ia(self, programme: PathBuf) -> Self;
    /// Une fois au lancement : rouvre la porte des IA si l'utilisateur l'avait laissée ouverte.
    pub fn reprendre_porte_ia(self: &Arc<Self>);
    /// Comment installer une nouvelle version ici. Sans lui, Régie renvoie à la page de la version.
    pub fn avec_installateur(self, installateur: Installateur) -> Self;
    /// Vérifie la demande, l'exécute, rend la réponse qui porte le même nom.
    pub fn agir(&self, action: Action) -> Result<Reponse, Erreur>;
    /// Un dossier ou des fichiers que l'utilisateur vient de choisir ou de déposer. Rend les `lieu` à redonner dans une action.
    pub fn autoriser(&self, lieux: &[PathBuf]) -> Result<Vec<String>, Erreur>;
    /// Le fichier derrière une adresse de média, ou un refus.
    pub fn media(&self, adresse: &str) -> Result<PathBuf, Erreur>;
    /// Le chemin réel de ce que l'utilisateur veut montrer ou glisser dehors : fichier d'une vidéo, morceau ou preuve de la bibliothèque, journal (`Cible::Journal`, qui se montre mais ne se transforme, ne s'envoie et ne se jette pas : ces gestes traitent des vidéos et des sons).
    pub fn montrable(&self, cible: &Cible) -> Result<PathBuf, Erreur>;
    pub fn ecouter(&self, oreille: Box<dyn Fn(Evenement) + Send + Sync>);
    /// Arrête les travaux, attend leur fin (5 s au plus), rend le verrou.
    pub fn fermer(&self);
}
```

`Regie` se partage entre fils (`Send + Sync`). La fenêtre, le banc et la porte des IA appellent cette même fonction `agir`. *Une commande par action obligerait à recopier chaque signature côté écran.*

Cinq gestes n'y passent pas, parce qu'ils appartiennent à la machine : choisir un dossier, choisir des fichiers, montrer un fichier, glisser un fichier dehors, ouvrir un lien `https`.

### Vue des écrans

`ecrans/plateforme/plateforme.ts` a deux réalisations, `fenetre.ts` et `banc.ts`, choisies au démarrage selon la présence de Tauri.

```ts
type Donnees<T extends Action['type']> = Extract<Reponse, { type: T }>['donnees'];

interface Plateforme {
  agir<T extends Action['type']>(action: Extract<Action, { type: T }>): Promise<Donnees<T>>; // rejette une ErreurRegie
  ecouter(oreille: (evenement: Evenement) => void): () => void;
  media(adresse: string): string;
  choisirDossier(): Promise<string | null>; // un `lieu` déjà autorisé
  choisirFichiers(genre: Genre): Promise<string[]>; // des `lieux` déjà autorisés ; `autre` : tous les fichiers
  quandDepot(oreille: (lieux: string[]) => void): () => void;
  montrer(cible: Cible): Promise<void>;
  glisser(cibles: Cible[]): Promise<void>;
  ouvrirLien(adresse: string): Promise<void>;
  connecterInstagram(adresse: string): Promise<AutomationsVues | null>;
  fermerConnexion(): Promise<void>;
}
```

| Geste | Fenêtre (Tauri) | Banc (`http://127.0.0.1:<port>`) |
|---|---|---|
| `agir` | commande `agir { action }` | `POST /agir`, l'action en JSON ; 200 et la `Reponse`, ou 400 et l'`Erreur` |
| `ecouter` | événement `regie` | `GET /evenements` (flux d'événements du navigateur) |
| `media` | `convertFileSrc(adresse, 'regie')` | `/m/<jeton>`, avec plages d'octets |
| l'image d'un export | `POST regie:export/<travail>?p=<place>&i=<image>`, de la fenêtre `main` seulement | la même adresse, 4 Mo au plus par envoi ; aucun chemin ne vient de la page. Les images qu'une IA demande d'un montage passent par la même route, dans une seconde réception : un export et une image avancent ensemble |
| une prise de voix | `POST regie:prise/<prise>?p=<place>`, de la fenêtre `main` seulement | la même adresse, 4 Mo au plus par envoi. L'enregistrement attend dans `Lieux::donnees`, sous `prises/`, et n'entre dans la bibliothèque qu'une fois converti en WAV : abandonné, ou l'appli fermée, il n'en reste rien |
| `choisirDossier` | commande `choisir_dossier` | `POST /choisir` : rend le dossier donné au lancement du banc (`--choix`) |
| `choisirFichiers` | commande `choisir_fichiers { genre }` | `POST /choisir-fichiers` : rend les fichiers de ce genre posés dans le dossier de `--choix` |
| `quandDepot` | événement de dépôt de Tauri, passé par `autoriser` | `POST /deposer`, appelé par les essais ; annoncé dans le flux d'événements |
| `connecterInstagram` | commande `connecter_instagram` : la fenêtre de connexion à Fewchat | absent ; les essais d'écran le jouent |
| `montrer`, `glisser`, `ouvrirLien`, `fermerConnexion` | commandes `montrer`, `glisser`, `ouvrir_lien`, `fermer_connexion` | `POST /geste` : noté, relu par les essais avec `GET /gestes` |

**La règle de contenu** (`tauri.conf.json`) dit à la page ce qu'elle peut charger et joindre. Tauri ne la donne qu'aux pages : `appli/fenetre.rs` crée la fenêtre lui-même pour la poser aussi sur les fichiers de code. *Un fil (Worker) naît d'un de ces fichiers : sans elle, il pourrait joindre n'importe quelle adresse.*

**Adresse de média** : `m/<jeton>`, le jeton étant fabriqué par `commandes` pour un fichier précis et gardé en mémoire (20 000 au plus, les plus anciens retirés). Le poids ou la date du fichier change, et l'adresse change : dès que Régie l'a vu, l'ancienne n'ouvre plus, et les écrans qui l'ont encore sont prévenus. *La fenêtre garde en mémoire l'image d'une adresse : une couverture refaite sous le même nom y resterait l'ancienne.* L'écran n'y voit aucun chemin et ne peut pas en inventer. La fenêtre et le banc y ajoutent leur début d'adresse et servent des plages d'octets, par morceaux de 1 Mo. Demandé sans plage, un fichier part entier jusqu'à 64 Mo, et est refusé (413) au-delà : le couper le tronquerait sans le dire.

## Sur le disque

Le dossier de Régie, visible et choisi par l'utilisateur :

```
Mes vidéos/<titre>/       une vidéo par dossier, avec « 1 Script », « 2 Images », « 3 Clips », « 4 Voix et sons », « 5 Montage » et « 6 Publication »
Bibliothèque/<rayon>/     les sons et les images eux-mêmes : « Musiques », « Bruitages », « Voix », « Images »
Données de Régie/         ce que l'appli note pour elle, détaillé ci-dessous
```

*Pourquoi trois dossiers : qui part de zéro range ses fichiers dans les deux premiers sans croiser les notes de l'appli.* Un dossier d'avant ce rangement est converti à son ouverture (`atelier/convertir.rs`) : que des renommages, `atelier.json` en dernier, donc une coupure se reprend à l'ouverture suivante.

`commandes/emplacement.rs` dit où il est, et lui seul. Dans un dossier déjà rempli, un projet par exemple, il devient `<projet>/Régie`. *Ses notes ne se mêlent pas aux fichiers du projet.* Il se déplace en entier, vers un autre endroit du même disque : un seul renommage, puis `reglages.json`, qui remet le dossier à sa place s'il ne s'écrit pas. Coupé entre les deux, Régie le dit perdu et l'utilisateur le montre. *D'un disque à l'autre il faudrait copier, et une copie coupée laisserait deux moitiés.* Ce geste n'est pas dans l'historique, qui est dans le dossier : l'annuler, c'est le remettre où il était.

Les dossiers se relisent seuls (`sources/relire_seule.rs`) : à l'ouverture, au retour dans la fenêtre, avant de relier Metricool, et quand une IA demande ce qui attend. *Une vidéo rangée ailleurs perdait ses fichiers jusqu'à ce que l'utilisateur pense à « Relire maintenant ».* Cette relecture ne laisse rien à annuler : annulée, une vidéo trouvée reviendrait à la suivante ; elle se retire. Elle ne prend jamais plus d'un vingtième du temps, et laisse pour la fois suivante une nouvelle vidéo dont un fichier s'écrit encore. Une copie dans un dossier laissé de côté n'empêche pas de reconnaître une vidéo déplacée.

Les sons vus dans les dossiers (`sources/sons.rs`) restent en mémoire, 5 000 au plus, et chaque relecture les retrouve. `bibliotheque/trouves.rs` les montre par pages et ne copie que ceux qu'on prend. Une source dont l'usage est « sons » ne fait aucune vidéo. *La version 1.0.0 en ferait une de chaque son : le fichier de l'atelier passe en version 2, dans ce cas seulement ; elle le montre encore, mais n'y note plus rien et demande une mise à jour. Pour la même raison, un élément du rayon « Voix » s'écrit en version 2.*

Une vidéo naît dans « Mes vidéos », dans un dossier déjà suivi, ou dans un dossier désigné (`sources/endroit.rs`), que Régie se met alors à suivre.

Dans « Données de Régie » :

```
atelier.json              FicheAtelier : étapes, sources ; 32 Mo au plus ; en version 2 dès qu'une source est un dossier de sons, sinon en version 1
fiches/<id>.json          Fiche : une par vidéo ; 16 Mo au plus, et 256 Mo pour toutes
textes/<id>/<cle>/<version>.txt    20 versions par texte pour l'utilisateur, 10 pour une IA ; <cle> = empreinte du chemin
historique/<id>.json      une par action qui touche plusieurs vidéos, l'atelier ou la bibliothèque, ou qui fait entrer ou sortir une vidéo ; 100 au plus de l'utilisateur, et 100 d'une IA
historique/<video>/<id>.json    celles d'une vidéo, dans les mêmes limites, pour les 12 dernières vidéos où l'utilisateur a agi et les 12 dernières où seule une IA a écrit
paroles/<id>.json         Paroles : ce qui est dit dans une vidéo, mot par mot ; 16 Mo au plus
idees/<id>.json          Idee : une idée ou une accroche ; 256 Ko au plus, et 64 Mo pour toutes
automations/<id>.json     Automation : une réponse automatique notée par l'IA ou l'utilisateur
bibliotheque/<id>.json    Element : un son ou une image ; 1 Mo au plus, et 64 Mo pour tous
bibliotheque/<id>/preuves/<fichier>
polices/<nom>.ttf         celles de l'utilisateur, .otf et .woff2 aussi ; 30 Mo au plus chacune, 100 au plus. Retirées, elles sont notées dans `atelier.json` et leur fichier reste : ça s'annule
couvertures/<video>/<empreinte>.jpg    les 10 dernières images fabriquées pour une vidéo, pour y revenir ; 10 de plus pour celles d'une IA (`-ia`)
.verrou
```

L'ordinateur, dans `Lieux::donnees` : `reglages.json` (emplacement de l'atelier et des sources), `cache/` (5 Go au plus, les plus anciens retirés d'abord), `journal.jsonl` (5 Mo au plus), `porte.json` (où frapper et avec quel jeton ; seulement pendant que la porte des IA est ouverte), `modeles/` (celui qui écoute les paroles, 1,6 Go, hors du cache : *il serait à reprendre sans prévenir*), `fewchat.json` (l'adresse et la copie de ce que Régie y a lu ; sa présence veut dire « connecté »), `metricool.json` (la copie de ce que Régie y a lu, et à quelle vidéo chaque publication est reliée ; même règle), `intention-<atelier>.json` (ce qu'on est en train d'écrire, relu après une coupure ; gardé hors de l'atelier pour qu'un autre ordinateur ne le rejoue pas).

`sauvegardes/<atelier>/<instant>-<motif>/`, dans `Lieux::donnees` aussi, est une copie des notes de l'atelier : une par jour, et une avant chaque retour. *Dans l'atelier, elles partiraient avec lui.* Régie en garde le même nombre pour chaque motif (`jour`, `main`, `ia`, `retour`, `retour-ia`), et ne copie que ce qu'elle y a écrit, dans une limite de taille. L'état d'avant un retour demandé par une IA a ses propres places. *Il porte seul le travail que ce retour a défait : les sauvegardes suivantes de cette IA le chasseraient.* Il en reste au moins sept, plus la première de chacun des sept derniers jours où une IA est revenue. *Elle peut revenir dix fois dans une journée, et seule la première copie porte ce que l'utilisateur avait fait.* Celle du jour qui échoue se dit à l'Accueil et dans les réglages jusqu'à la prochaine réussite (`Demarrage::sauvegarde_ratee`). *L'utilisateur se croirait protégé.* Un retour demandé par une IA se dit à l'Accueil jusqu'à ce que l'utilisateur ouvre la liste des sauvegardes (`Demarrage::retour_ia`). *Régie se réveille sans fenêtre pour une IA, et l'avis passerait sans personne pour le lire.* `reglages.json` n'y est pas : y revenir ne rend à une IA aucun droit décoché.

L'exemple, dans `Lieux::donnees` lui aussi :

```
exemple/exemple-regie.json    la marque : chaque fichier posé, sa taille et son empreinte
exemple/Regie/                son atelier, avec deux sons et une image dans sa bibliothèque
exemple/Potager au balcon/    sa source
exemple/ordinateur/           ses propres réglages, le temps de le fabriquer
exemple-garde/<date>/         ce que l'utilisateur y avait mis, ou remplacé
```

« Radis en 25 jours » y arrive prête à publier, et les autres ont de quoi régler : son au niveau des réseaux, musique connue, points déjà regardés (`exemple/depart.rs`). *Sans elle, on quitterait l'exemple sans avoir vu à quoi ressemble une vidéo prête.* Refaite, sa vidéo garde un son à −14 LUFS et une crête sous −1 dBTP.

`reglages.json` porte un champ `exemple` : ses sources quand on y est, rien sinon. Il dit seul si on est dans l'exemple. L'atelier et les sources de l'utilisateur restent à côté, intacts. *Écraser ces champs puis les rétablir perdrait l'atelier de l'utilisateur à la première coupure.* Un vrai dossier de l'utilisateur ne s'y ajoute pas : quitter l'exemple efface ce qu'il contient.

- **Entrer** : la marque, les fichiers, l'atelier et ses fiches, puis `reglages.json`. Coupé avant ce dernier, on n'est pas dedans, et le démarrage suivant efface le reste.
- **Sortir** : `reglages.json`, puis l'effacement. Coupé entre les deux, le démarrage suivant finit d'effacer.

## Règles

1. **Écrire** : fichier à côté, `sync_all`, renommage, dans `ecriture.rs` seulement. Un lot de fiches se note d'abord en entier dans l'intention, puis ne vide le cache du disque qu'une fois, à la fin. Ce que Régie ne saurait pas relire ne s'écrit pas : l'action est refusée avant la première écriture. Une fois le fichier en place, un ménage qui échoue (rendre le nom durable, retirer les actions ou les versions en trop) se note au journal, et l'action est réussie. *Dire « raté » ferait effacer, ou refaire, ce qui est écrit.* Une action coupée en route se finit dans `Etat::atelier`, par où passent toutes les actions, avant que la suivante lise quoi que ce soit. *Sinon elle calcule sur une mémoire en retard, et une vidéo change sans l'autre.* Un fichier réécrit garde ses droits, sa liste d'accès et sa date de création (Mac et Windows), et ses étiquettes (Mac) : `identite.rs`. Un fichier neuf n'est lisible que de l'utilisateur. *Il porte peut-être le texte d'un fichier privé, et une copie plus ouverte que l'original le montrerait aux autres comptes de l'ordinateur.*
2. **Révision** : une fiche est relue juste avant d'être écrite. Si sa révision a changé, la modification est reposée sur la version du disque quand elle porte sur autre chose ; sinon l'erreur est `change_ailleurs`.
3. **Annuler et rétablir** : une action garde l'état d'avant et l'empreinte de l'état d'après. Elle ne s'annule que si rien n'a changé depuis. Un texte retrouvé tel qu'il était juste avant l'action compte aussi pour intact. *L'action se note avant d'écrire le texte : si le disque refuse l'écriture, il est resté dans cet état, et la vidéo n'aurait plus rien pu annuler.* Une action qui a créé une source ne s'annule pas tant qu'une vidéo venue après elle y est encore : la source partie, cette vidéo n'aurait plus de dossier. Annulée, elle reste dans l'historique et garde à son tour l'état qu'elle vient de défaire : rétablir est le même geste joué dans l'autre sens. Une nouvelle action au même endroit (la même vidéo, ou l'historique commun) fait oublier celles qui y sont annulées ; celle d'une IA les laisse, pour que l'utilisateur puisse encore rétablir. Hors de l'atelier, elle ne touche qu'à deux sortes de fichiers, et seulement s'ils sont tels que Régie les a laissés : un texte, dont l'état remplacé est d'abord gardé dans `textes/` et qui ne s'efface que vide ; la couverture que Régie a fabriquée, dont l'image est d'abord gardée dans `couvertures/`. La liste montre toujours la plus récente, quoi qu'elle pèse, puis les autres tant qu'elles tiennent ensemble dans 128 Mo. *Une action sur des milliers de vidéos pèse des centaines de Mo.*
4. **Chemins** : relatif, sans `..`, résolu liens compris, puis comparé à la source ou à l'atelier. Un dossier jamais passé par `autoriser` est refusé. L'atelier peut venir de quelqu'un d'autre : chacun de ses morceaux passe par `chemins::morceau`, qui refuse un lien ou une autre sorte de fichier ; seule la racine peut être un lien, puisque l'utilisateur l'a choisie.
5. **Fichiers de l'utilisateur** : jamais modifiés, sauf un texte qu'il modifie dans l'appli. À côté de ses vidéos, Régie fabrique `<nom>-finale.mp4` (`.m4a` pour un podcast), son `.srt` à l'export d'un montage si on le demande, et `<nom>-couverture.jpg`. Elle ne remplace que ceux-là, tant que leur contenu est l'une des versions qu'elle y a écrites (`Fabrique::empreintes`, et `sous_titres` pour le `.srt`). Changés par un autre programme, ils sont à l'utilisateur : la version suivante prend un autre nom, sauf le `.srt`. Le son d'un montage exporté seul (`<nom>-son.m4a` ou `.wav`) n'est noté dans aucune fiche : jamais remplacé, il se reconnaît à son nom (`fabriques.rs`). Un seul endroit efface un dossier entier, `exemple/effacer.rs` : il ne reçoit aucun chemin, ne suit aucun lien et refuse un dossier sans marque. Il n'efface que ce que Régie a écrit : dans l'atelier de l'exemple, ce qui porte la place et le nom exacts d'un de ses fichiers ; à côté des vidéos, les fichiers de la marque restés tels quels, les textes de la marque même retouchés, et les textes vides ; partout, les fichiers du système (`.DS_Store`…). Tout le reste part dans `exemple-garde/`, `Videos/` et les scripts écrits de `Projets/` compris, et l'appli dit où. *L'utilisateur a pu supprimer l'original depuis.*
6. **Lecture tolérante** : champ inconnu ignoré, champ manquant rempli par défaut, fichier illisible mis de côté et signalé. Une `version` plus récente que l'appli : lecture seule, et on le dit. Un fichier de l'atelier ou un texte se lit par `chemins::lire_borne` : fichier ordinaire vérifié avant de l'ouvrir, et taille bornée. Une fiche, `atelier.json` ou une action de l'historique qui dépasse ce que Régie peut écrire (`formats/verifier.rs`) compte pour illisible : signalée ou passée, jamais écrasée.
7. **Programmes** : arguments en liste, durée bornée, arrêtables, dans `programmes.rs` seulement. FFmpeg : `-nostdin -protocol_whitelist file,pipe`. `curl` est le seul programme à toucher au réseau : `--disable` d'abord, pour ignorer les réglages de l'utilisateur, puis `https` seulement, renvois compris. C'est toujours celui du système (`regie_medias::curl`). Les programmes livrés se prennent à côté de l'appli ; `claude`, que l'utilisateur a installé, se cherche ailleurs, et celui qu'un autre compte de l'ordinateur pourrait changer est passé (`medias/programmes.rs`).
8. **Travaux longs** : tous dans un même registre, qui sait les arrêter et attendre leur fin.
9. **Erreurs** : une phrase simple qui dit pourquoi et quoi faire. Le détail va au journal, avec l'identifiant de l'opération, sans chemin ni nom de fichier.
10. **Bibliothèque** : un élément porte les 40 premiers caractères de l'empreinte de son fichier : le même fichier ajouté deux fois, ici ou sur un autre ordinateur, est le même élément. Retirer un élément ou une preuve n'efface que sa fiche : l'annulation retrouve le fichier. Régie dit ce que la licence notée exige, jamais « tu as le droit ». La recherche générale trouve un élément par son titre, son auteur et ses étiquettes, après les vidéos ; `TROUVAILLES_MAX` borne l'ensemble.
11. **Écrans** : chaque page du menu dit à quoi elle sert, d'où vient ce qu'elle montre et quoi y faire, dans `textes/explications.ts` ; un essai refuse une page sans explication. Chaque zone a ses quatre états (vide, en cours, en erreur, avec contenu). Tout se fait au clavier. Le contrôle ne dit « Prête » qu'à un endroit, `ecrans/video/controle/reponse.ts` : le moteur a compté ce qui reste, il n'en reste rien, et la vidéo est mesurée. Une vidéo ouverte se relit à chaque annonce, et quand on revient à la fenêtre. *Régie ne surveille pas les dossiers : un film exporté à nouveau garderait la réponse d'avant.* Les comptes partent tous ensemble vers le moteur : `ecrans/reglages/useComptes.ts` les relit juste avant chaque envoi, un geste après l'autre.
12. **Où en est une vidéo** : elle est prête à la dernière étape de sa liste, et cette règle ne s'écrit que dans `ecrans/donnees/etapes.ts`. « À finir », « Prêtes » et « En ligne » ne partagent aucune vidéo ; « Programmées » montre toute vidéo datée, même encore à finir. Prête et sortie partout où elle était prévue, elle se lit dans « En ligne » avant même d'y être rangée. *Comptée dans « À finir », une vidéo que l'utilisateur vient de ranger dans « Prête » passe pour un bug.*
13. **Le dossier choisi** : chaque dossier ajouté est souvent un projet à part. Le menu en choisit un, l'onglet le retient pour lui seul (`ecrans/donnees/dossierChoisi.ts`), et tout écran qui montre des vidéos passe par `useVideos`. Les idées, la bibliothèque, le ménage, les erreurs et les questions d'une IA restent communs. Une IA voit tous les dossiers, chaque vidéo avec le sien.
14. **Les onglets de la fenêtre** : `ecrans/coquille/onglets.ts` est seul maître de la liste, de l'onglet choisi et du passé de chacun. Un seul écran vit à la fois : changer d'onglet le démonte et remonte l'autre, à la même hauteur et à la même seconde. L'ordre se change par `useDeplacerOnglet.ts` : l'onglet tiré suit le pointeur, l'ordre ne bouge qu'au lâcher. *Garder vingt écrans vivants garderait vingt lecteurs.* Le navigateur n'a qu'un passé pour toute la fenêtre, d'où le numéro que chaque entrée porte dans `history.state`.

## La musique d'une vidéo

La pose part toujours de la vidéo sans musique, jamais de la dernière version finale. *Sinon chaque essai ajouterait une musique par-dessus la précédente.* L'image n'est pas recompressée.

- **Même son à l'écoute et dans le fichier** : `ecrans/son/mixage.ts` et `crates/commandes/src/pose/mixage.rs` appliquent la même règle, tenue par les mêmes exemples chiffrés, `crates/commandes/src/pose/vecteurs-*.json`. L'un ne change pas sans l'autre.
- **À jour ou dépassée** : `Fabrique::reglages` est l'empreinte de tout ce qui change le son (recette, vidéo de départ, pistes allumées). Un élément étant nommé d'après son contenu, son identifiant suffit.
- **La pose n'est pas une action annulable** : défaire un volume après avoir posé rend la version finale dépassée, sans y toucher. Une seule exception : quand elle prend la place d'une version finale choisie par l'utilisateur.
- **L'onde vient du moteur** : la dessiner dans l'écran demanderait d'y lire le fichier entier. Elle se garde tant que le poids et la date du fichier tiennent, dans le cache comme dans l'écran.
- **« S'ajoute dans l'application »** (`dans_le_reseau`) : la musique vient du catalogue du réseau, au moment de publier. L'étape est remplie, et Régie n'a rien à poser ni à créditer.
- **Les crédits supposent l'œuvre modifiée** : sous une vidéo, elle l'est toujours, et Creative Commons demande de le dire. La légende les reçoit tels que le moteur les écrit, espaces insécables compris.
- **Ce que Régie fabrique n'est jamais pris pour une nouvelle vidéo**, et ne change pas ce qui se regarde : la vidéo de départ, avec les pistes par-dessus, a le même son.

## Le contrôle

Avant de publier, `crates/commandes/src/controle/` dit ce qui reste à régler, réseau par réseau. `faits.rs` lit, chaque famille juge sans rien lire, `mod.rs` en fait une réponse. *Un jugement qui lirait ne pourrait ni s'essayer seul, ni servir à la fois à la liste et à la fiche.*

- **Jamais « prête » sans mesure** : le volume est un point de toute vidéo dont le fichier est là, et il ne s'écarte pas tant qu'il n'est pas mesuré. Un son qui va changer (musique à poser) compte comme pas mesuré.
- **Une mesure par version du fichier** : volume, crête et passages figés viennent d'une seule lecture de FFmpeg, gardée dans le cache. Ouvrir une vidéo en cours la lance ; une liste ne lance rien. Arrêtée ou ratée, elle attend qu'on la redemande. Un fichier dont la lecture s'arrête plus d'une seconde avant la durée annoncée est refusé. *Un export coupé en route se lit sans erreur jusqu'à la coupure : il passerait pour vérifié en entier.* La version se reconnaît à la taille et à la date, et à l'ouverture à une empreinte du contenu : un autre fichier de même taille et de même date se remesure. Une liste ne relit aucun fichier : elle ne l'apprend qu'une fois la vidéo ouverte.
- **Le seuil s'applique après la mesure** : elle garde tous les passages figés d'au moins une demi-seconde. *Changer le seuil d'un compte ne remesure rien.* Il se dit « à partir de », pour un compte comme pour une erreur à ne plus refaire. *L'un disait « plus de » : une image arrêtée pile au seuil était marquée d'un côté et passée sous silence de l'autre.*
- **Une décision porte sur ce qui a été trouvé** : l'empreinte des constats, de la vidéo quand le point en dépend, des réseaux pour les zones, des retours ouverts, de la phrase d'une erreur à regarder. Autre chose de trouvé, et le point se rouvre ; revenu comme avant, la décision vaut de nouveau. Chaque point donne cette empreinte (`pour`), et la réponse la renvoie : si elle n'est plus la même, l'action est refusée (`change_ailleurs`) et l'écran relit. *Sinon une réponse donnée devant l'ancienne version vaudrait pour la nouvelle, que personne n'a regardée.*
- **Les erreurs qui reviennent se comptent une fois par vidéo**, corrigées ou non. Notée par l'utilisateur, une erreur cesse d'être comptée s'il se reprend, ou la juge bonne sur le même fichier. *Rien n'a pu y être corrigé : c'était un clic de trop.* Celle que la mesure trouve n'est pas un geste : rien dans l'historique, et l'annulation d'un geste ne l'efface pas. Elle se note à la fin de la mesure, et à l'ouverture d'une vidéo déjà mesurée. *Une erreur écrite ou un compte changé après la mesure se voyait dans la vidéo sans jamais être compté.*
- **Une image arrêtée se juge par demi-seconde** (`medias/figes.rs`) : sur chaque suite de 15 images, l'écart entre la valeur la plus haute et la plus basse de chaque point ; elle est arrêtée quand aucun point ne s'écarte de plus de 16 sur 255. *Une moyenne de toute l'image (`freezedetect`) prend les retouches de l'encodeur pour un mouvement, ou un petit objet qui bouge pour un arrêt.* Voulu aussi : un chiffre qui change chaque seconde donne des passages d'une seconde, un éclair d'une image coupe l'arrêt en deux, un motif qui clignote deux fois par seconde n'est pas un arrêt, une lumière qui baisse de 3 % par seconde en est un. Une image qui finit avant le son, ou commence après lui, est arrêtée pendant ce temps-là. *Le lecteur montre alors une image immobile, et la vidéo passait pour prête.*
- **Limite connue** : une image couverte de bruit fort, exportée avec peu de débit, voit encore son arrêt coupé en morceaux. *Les recoller prendrait un diaporama pour une image figée.*

## Les paroles

`whisper-cli` écoute la vidéo sur l'ordinateur : ni le son ni le texte ne partent ailleurs.

- **Rien sans un clic** : ni écoute, ni téléchargement, et la taille du modèle est dite avant. Il se télécharge avec le `curl` du système, en `https` seulement, et reprend après une coupure ; déjà sur l'ordinateur, il se choisit. Il ne prend son nom qu'une fois son empreinte vérifiée. *Elle garde de tout ce que le réseau peut abîmer ou remplacer, sans brique réseau à entretenir.* Ensuite, seule sa taille est regardée. *Le relire à chaque ouverture prendrait 1,6 Go.* L'adresse, la taille et l'empreinte sont ensemble, dans `ModeleAttendu`.
- **Une écoute à la fois sur l'ordinateur**, un téléchargement ou un choix de modèle à la fois. Ses deux fichiers de passage (le son, le résultat) sont dans `modeles/` sous un nom fixe, et `whisper-cli` ne reçoit que des noms, depuis ce dossier. *Sous Windows, un accent dans le nom du compte se perdrait en route.* L'écoute suivante retire ce qu'un arrêt brutal y a laissé.
- **On écoute la vidéo sans la musique de Régie**, et les paroles gardent le repère du fichier écouté. S'il change, le texte reste, et l'écran dit qu'il vient de la version d'avant.
- **Les mots se lisent dans le texte du segment**, les jetons ne donnent que leurs instants (`paroles/lire.rs`). *`whisper-cli` peut couper une lettre entre deux jetons, et son fichier n'est alors plus de l'UTF-8.*
- **Corriger une phrase** renvoie le texte que l'écran montrait (`avant`) : s'il n'est plus le même, la correction est refusée (`change_ailleurs`). Les mots inchangés gardent leur instant, les nouveaux se partagent le temps laissé entre leurs voisins.
- **Réécouter remplace tout, et s'annule** : l'action garde les paroles d'avant, corrections comprises, telles qu'elles sont au moment d'écrire. Une correction ne garde que sa phrase et sa place. *Des corrections faites à la main ne se refont pas.*
- **Le modèle invente dans les silences** : une phrase sans lettre ni chiffre, ou entièrement dans un silence, est retirée. Limite connue : sur de la musique seule, rien ne le voit.
- **Des sous-titres coupés à chaque pause**, puis à la ponctuation, puis au milieu (`paroles/sous_titres.rs`, bornes `SOUS_TITRE_*`), jamais deux à la fois. L'export ne remplace aucun fichier.
- **Un montage écoute ses propres fichiers** (`montages/entendre/`) : les plans qu'on entend et les pistes de voix, sur le seul passage utilisé. Deux passages d'un même fichier à moins de cinq secondes n'en font qu'un. *whisper recharge son modèle à chaque passage, et comprend mal un bout sans ce qui l'entoure.* Les phrases sont gardées en temps du fichier : couper ou déplacer un plan emporte ses sous-titres.
- **L'écoute et les sous-titres partagent une file** (`travaux/file.rs`). *Les deux se servent des mêmes fichiers de passage.*
- **Les sous-titres se posent sur le montage du moment**, en un geste qui s'annule. Le montage reste libre pendant l'écoute : un média retiré entre-temps perd ses phrases, un fichier changé fait tout refuser. Ce qui n'a pas été réécouté reste. *Raccourcir puis rallonger un plan perdrait sinon des corrections.*
- **Les paroles d'une vidéo montée sont ses sous-titres** (`montages/paroles.rs`), pour l'écran, la recherche et une IA : `du_montage`, à côté de l'écoute. *Les instants de la vidéo de départ ne valent plus après une coupe.*
- **Le fichier `.srt` d'un montage remplace celui d'avant**, comme la vidéo qu'il accompagne. *Un ancien texte sous le nom de la nouvelle vidéo serait lu avec elle.* Pour la même raison, un export sans sous-titres retire celui que Régie y avait écrit, tant que personne ne l'a changé. Si la place est à l'utilisateur, la vidéo sort sans lui et l'export le dit. *Sous un autre nom que la vidéo, aucun lecteur ne le trouverait.*
- **Des langues qui séparent les mots par une espace** seulement, pour l'instant (`Langue`, la langue parlée dans la vidéo ; celle de l'appli est `LangueAppli`).

## La boîte à outils

- **Le fichier de départ ne bouge jamais** : ce qui est fabriqué se pose à côté s'il est dans une source où l'on peut écrire, sinon dans `Sorties/` de l'atelier.
- **Le nom dit ce qui a été fait** (« allégé », « converti », « vertical »…), sauf un son tiré d'une vidéo. *Sans ce mot, une version fabriquée passait pour un original plus récent et prenait sa place dans la vidéo.*
- **Le poids annoncé est un plafond**, tampon de l'encodeur et conteneur compris.
- **Convertir recopie l'image quand tout lecteur la lit** : H.264, 8 bits, une teinte pour quatre points. Sinon elle est refaite.
- **La durée se compte en parcourant le fichier** quand il ne l'écrit pas ou que FFprobe la devine. La taille d'une photo en carreaux se lit sur son groupe, pas sur un carreau.
- **Un lot part en entier ou pas du tout** : la place dans la file est vérifiée avant le premier.
- **Le volume s'arrête à −10 LUFS** (`OUTIL_LUFS_MAX`) : au-dessus, le limiteur ne suit plus.
- Limites connues : une vidéo HDR n'est pas ramenée aux couleurs ordinaires ; régler le volume d'un son rend un `.m4a`.

## Le ménage

- **Rien n'est jeté que la dernière recherche n'ait montré**, dans cet atelier-là, et chaque fichier est revérifié juste avant. Un seul accès au bilan : `Menage::bilan_de`.
- **Il part à la corbeille du système**, jamais effacé. Sans corbeille, c'est refusé et dit. *Linux : pas encore fait.*
- **Le dernier exemplaire reste**, comme ce dont une vidéo se sert.
- **Verrous, toujours dans cet ordre** : `geste`, puis l'état. *La recherche prend `geste` avant son dernier regard : ce qui a été jeté pendant ses lectures ne revient pas dans le bilan.*
- Le bilan ne survit pas à la fermeture de Régie.

## L'envoi au téléphone

Une page servie par Régie elle-même sur le réseau local, le temps de prendre des fichiers. Rien ne passe par Internet.

- **Elle n'existe que pendant l'envoi** : dix minutes (`ENVOI_S`), ou jusqu'au clic, ou jusqu'à la fermeture de Régie. Un téléchargement en cours est coupé, sauf ses derniers octets déjà remis au système : un fichier de quelques centaines de Ko peut finir de partir. Le « pris » du journal veut dire remis au système. C'est un travail du registre, un seul à la fois : le suivant ferme le précédent.
- **Seulement sur l'adresse privée de l'ordinateur**, jamais sur toutes à la fois. Elle est donnée de l'extérieur (`avec_reseau`). *Le banc et les essais restent sur `127.0.0.1` : ouvrir le Wi-Fi ferait demander l'autorisation du pare-feu.*
- **L'écran dit quand l'ordinateur a perdu l'adresse du lien** (`EnvoiVu.joignable`, regardée chaque seconde) : un Wi-Fi coupé, un autre réseau. Le lien reste ouvert, et resservira si l'adresse revient. *Vu le 25/12/2026 : le Wi-Fi d'un Mac s'est coupé seul pendant cinq minutes, et l'écran montrait toujours un code qui ne menait nulle part.*
- **Tout est derrière un jeton au hasard**, neuf à chaque envoi ; le reste reçoit la même réponse vide. Les fichiers se demandent par leur rang, jamais par un nom, et chacun est revérifié à chaque demande : retiré, ou changé de taille ou de date, il n'est plus servi. *Un programme de l'ordinateur qui le remplace en imitant les deux passerait ; il pouvait déjà lire et écrire le dossier.*
- **La liaison n'est pas chiffrée** : l'adresse et les fichiers sont lisibles par qui écoute le Wi-Fi. *Un certificat fait par l'ordinateur ferait afficher une alerte au téléphone.*
- **Une demande par connexion, seize connexions au plus**, coupées si elles n'envoient rien pendant 5 s ou ne prennent rien pendant 30 s. Limite connue : quelqu'un du même réseau peut occuper ces places et ralentir l'envoi, sans rien lire.
- **Ni adresse, ni jeton, ni nom de fichier** dans les traces ou le journal.
- **La page ne charge rien d'ailleurs**, et ses règles (`page.rs`) n'acceptent que son style et son script, par leur empreinte : les changer fait échouer un essai, qui donne la nouvelle.
- **Le code à scanner est fabriqué ici** (`code.rs`), d'une seule taille, 78 caractères au plus. Deux codes relus par le lecteur de macOS et par un décodeur écrit à part servent de témoins.
- **Les noms sont nettoyés** (`noms::nettoyer`) avant de partir : un signe invisible peut faire lire « 4pm.jpg » là où le fichier est un film.

## Les sorties, les chiffres et les idées

Régie ne lit aucun réseau et ne met rien en ligne : tout ce qu'elle sait ici vient de l'utilisateur, ou de l'IA qu'il a branchée.

- **Une seule autorité, la fiche de la vidéo** : ses sorties, leurs chiffres, l'idée et l'accroche dont elle vient. Le calendrier, l'accueil, « Programmées » et les vidéos d'une idée s'en déduisent. *Un calendrier à part finirait par dire autre chose que la fiche.*
- **Une sortie par réseau.** `prevue_le` est un projet, `sortie_le` un constat. L'heure prévue passée, Régie demande si la vidéo est en ligne ; elle ne le suppose jamais.
- **Les instants sont en temps universel**, comme partout sur le disque, et toujours avec une heure ; les écrans les montrent à l'heure de l'ordinateur. *Une date sans heure changerait de jour d'un fuseau à l'autre.*
- **Un chiffre absent n'est pas zéro** : `null` se lit « pas noté », et un graphique y laisse un trou. Un relevé porte l'instant où il a été lu et qui l'a noté.
- **Constater une sortie ne change pas l'étape** : l'écran propose de classer la vidéo en ligne, et l'utilisateur décide.
- **Une idée ne connaît pas ses vidéos** : retirée, elle laisse dans leur fiche un identifiant qui ne mène à rien, et la retrouver par « Annuler » rétablit le lien.
- **Une vidéo née d'une idée** reçoit un dossier et un script qui commence par l'accroche. Annulée, sa fiche part et ses fichiers restent, comme pour une copie. Son dossier ne prend jamais le nom de celui d'une autre vidéo de la source, même retirée ou disparue du disque. *Revenue, elle retrouverait là les fichiers d'une autre.*

## Les automations

Une automation répond en message privé à qui commente un mot. Elle vit dans un autre outil, et Régie la montre sans jamais y toucher. *Une automation écrit au nom de l'utilisateur à des inconnus : deux endroits pour la régler finiraient par se contredire.*

- **Deux provenances, au choix de l'utilisateur** : l'IA les note (`automations.rs`, annulable, sans mot de passe, pour n'importe quel outil), ou Régie lit un Fewchat (`fewchat/`). Une automation notée qui porte le nom d'une lue lui donne seulement ce qui lui manque. Notée « Fewchat » sans être dans le Fewchat connecté, elle se montre « Pas dans Fewchat » et ne compte plus parmi celles en service.
- **La lecture ne fait que des demandes `GET`**, à l'origine donnée et en `https`, sans suivre de renvoi. Fewchat n'a pas de porte pour les programmes : `fewchat/page.rs` lit ses pages. Une page qu'il ne reconnaît pas arrête la lecture, et la copie d'avant reste : une liste vide n'est crue que si Fewchat l'écrit.
- **Deux façons de se connecter, comme sur la page de Fewchat** : le mot de passe, ou Instagram. Pour Instagram, le moteur vérifie d'abord que l'adresse montre la page de connexion d'un Fewchat (`fewchat_repond`), car une fenêtre ouverte sur une mauvaise adresse resterait vide sans rien dire ; puis `crates/appli/src/connexion.rs` ouvre une fenêtre à part sur `/auth/login` et attend que Fewchat arrive dans `/admin/` ; elle y reprend le cookie `dms_session`, le confie au moteur sans passer par les écrans, puis se ferme. *Régie ne voit donc jamais le mot de passe d'Instagram, et le navigateur de l'utilisateur garde sa propre connexion pour lui.* Fewchat fixe la fin de cette connexion (90 jours) ; passé ce jour il renvoie vers sa page de connexion, et Régie demande de se reconnecter.
- **La fenêtre d'Instagram n'a aucun droit sur Régie** : les permissions ne nomment que la fenêtre `main`, et la fermeture, les fichiers lâchés et `regie://` se limitent à elle. Elle est privée, ne va qu'en `https`, ne télécharge rien et n'a pas le micro. *Sur le Mac, celui que l'utilisateur accorde pour les prises de voix vaut pour toutes les fenêtres de Régie.* `crates/appli/tests/connexion.rs` l'ouvre pour de vrai, cachée, devant un faux Fewchat dont la page essaie de commander Régie.
- **La clé, mot de passe ou connexion, va dans le trousseau du système** (`Coffre`, tenu par l'appli : Trousseau d'accès sur Mac, Gestionnaire d'informations d'identification sous Windows). Elle n'est ni dans un fichier, ni dans le journal, ni dans une réponse. Sans trousseau, la connexion n'est pas proposée. *Limite connue : un programme lancé dans la session de l'utilisateur, l'outil d'une IA compris, peut la demander au trousseau comme Régie le fait. L'écran le dit.*
- **Se connecter et se déconnecter restent à l'utilisateur** : la porte des IA refuse ces deux actions. Relire est permis.
- **Relue à l'ouverture de la page** si la copie a plus d'un jour. *Fewchat se lit une page par automation, et chacune lui fait interroger Instagram sur le quota de ses envois.*

## Metricool

Metricool programme des publications et garde leurs chiffres. Régie le lit pour remplir les dates prévues, les liens et les chiffres (`metricool/`). Elle n'y écrit rien.

- **Deux façons, au choix de l'utilisateur** : Régie le lit elle-même, ou une IA qui a déjà un accès le lit et note le résultat avec les actions ordinaires (`planifier`, `constater`, `noter_chiffres`).
- **La lecture seule est tenue par Metricool, pas par nous** : Régie ne demande que le droit `mcp:read`, et refuse une connexion qui en donnerait un autre. *Un bogue de Régie ne peut donc pas publier.*
- **L'accord se donne dans le navigateur de l'utilisateur** (`autorisation.rs`, `retour.rs`) : il y est déjà connecté, et Régie ne voit jamais son mot de passe. La réponse revient sur `127.0.0.1`, à un port ouvert le temps de la réponse ; `localhost` n'est proposé qu'en second, et si Régie tient aussi ce port sur `::1`. *Sinon, un autre programme pourrait y recevoir la réponse.* De même, une réponse qui ne porte pas le bon numéro est refusée.
- **Les clés vont dans le trousseau du système**, comme celle de Fewchat, avec la même limite. Sans trousseau, la connexion n'est pas proposée.
- **La fiche de la vidéo fait foi** (`rapprochement.rs`, `report.rs`). Une publication se relie seule quand son lien est déjà dans une fiche, ou quand son texte n'appartient qu'à une vidéo ; une seule phrase ajoutée ou retirée au moment de publier ne le change pas. Sinon Régie propose. *Les chiffres d'une vidéo posés sur une autre se verraient trop tard.* Une publication déjà reliée ne se relie plus jamais seule : ce que l'utilisateur défait reste défait. Chaque lien garde les sorties telles qu'elles étaient avant lui ; revenues à l'identique, le lien a été annulé, et la publication redemande sa vidéo.
- **Seule une proposition attend une réponse.** Une publication sans proposition se range à part, repliée, sans annonce ni ligne dans « à faire ». *Metricool rend tous les comptes de l'utilisateur, y compris ceux dont les vidéos ne sont pas dans Régie : à la première lecture, elle posait des dizaines de questions sans réponse possible.*
- **Une vidéo n'a qu'une publication par réseau.** Quand deux publications veulent la même place, le lien l'emporte sur le texte, et l'autre attend une réponse. *Une lecture ne se refuse pas pour cela : elle resterait bloquée à chaque ouverture.* Une publication ratée ne tient pas sa place : la même vidéo reprogrammée est reconnue.
- **Une publication dite en ligne mais sans aucun lien n'est ni reliée seule, ni proposée** : l'utilisateur peut encore la choisir. *C'est un brouillon, ou une publication retirée depuis : elle prenait la place de la vraie, sortie le lendemain avec un autre texte. Si Metricool n'a pas encore le lien, la lecture suivante le donne.*
- **Mettre de côté un échec le tait, sans délier** la publication sortie sur un autre réseau.
- **Une réponse mal comprise arrête la lecture**, et rien ne change. *Prise pour une liste vide, elle ferait passer toutes les publications pour retirées.*
- **Une période refusée se coupe en deux** (`lecture.rs`), jusqu'à une journée. *Metricool refuse une réponse trop longue, et le dit seulement dans une phrase en anglais : Régie coupe après tout refus, sans s'y fier. Un refus qui reste arrête la lecture.*
- **Une date corrigée dans Régie reste**, tant que celle de Metricool ne bouge pas, même après une nouvelle connexion : la copie d'avant sert encore à comparer.
- **Une vidéo dont toutes les sorties prévues sont en ligne passe seule dans « En ligne »**, et l'historique l'annule. *L'utilisateur l'aurait fait à la main pour chacune.*
- **Un chiffre que Metricool ne donne pas reste « pas noté »**. Ses chiffres couvrent Instagram, TikTok et YouTube, avec environ un jour de retard.
- **Relu à l'ouverture de la fenêtre, puis toutes les `METRICOOL_RELU_S`**, quelle que soit la page : un seul suivi pour toute la fenêtre (`SuiviMetricool.tsx`). *Lu seulement depuis le calendrier et les chiffres, il laissait les autres pages en retard.* Une lecture automatique ne s'annonce pas : son avis prendrait la place d'un « Annuler » en cours, et l'historique la garde. Sans internet, ou connexion terminée, elle ne se tente pas.
- **Se connecter et se déconnecter restent à l'utilisateur** : la porte des IA refuse ces deux actions. Relire, relier et mettre de côté sont permis.
- **Une IA ne reçoit que ce qui attend une réponse** (`porte_ia/metricool.rs`), et le compte des autres publications. La liste entière se demande avec `metricool`, sans les chiffres. *La réponse faite pour l'écran lui rendait toutes les publications sans vidéo à chaque lien posé, et l'utilisateur paie ce qu'elle lit.*

## La porte des IA

Une IA installée sur l'ordinateur tient l'atelier à la place de l'utilisateur, présent ou non : tout ce qu'il fait dans l'appli, elle le fait par ici. Fermée par défaut, la porte s'ouvre dans les réglages.

```
IA ⇄ regie --ia <porte.json> (crates/ia)  ⇄  127.0.0.1  ⇄  commandes/porte_ia → Regie::agir
```

- **`agir` prend un lot d'`Action`, les mêmes que celles des écrans.** Chacune passe par `Regie::agir` avec ses contrôles ; une refusée laisse passer les suivantes, et la réponse dit lesquelles. Le lot est une seule ligne d'historique, dont l'identifiant est celui du lot : il s'annule d'un geste. Les autres demandes de `DemandeIa` sont des raccourcis pour le quotidien : lire, écrire un script, répondre à un retour. *Une première porte ne laissait faire que huit choses. L'IA devait renvoyer l'utilisateur à l'écran pour tout le reste, et l'appli ne lui apportait rien de plus que ses fichiers.*
- **Régie ne refuse que ce qui ferait perdre quelque chose**, comme récrire un texte changé depuis sa lecture ; ce qu'elle jette va à la corbeille. Quelques gestes restent toujours à l'utilisateur : ouvrir ou fermer la porte, débrancher Claude Code, répondre à une question que l'IA lui pose, connecter ou déconnecter Metricool et Fewchat, et choisir les droits de l'IA. *Les deux premiers la couperaient sans qu'elle puisse revenir ; au troisième, elle se répondrait à elle-même ; au dernier, les cases ne voudraient plus rien dire.* Régie ne publie rien, pour personne.
- **L'utilisateur coche ce que son IA a le droit de faire** (`DroitIa`), et tout est coché au départ. *Il a préféré choisir plutôt que de voir Régie interdire des gestes d'office, comme dans les outils qui font travailler une IA.* `porte_ia/droits.rs` range chaque `Action` et fait seul autorité : une action nouvelle qui n'y est pas rangée empêche Régie de se compiler. `Regie::agir` l'appelle dès qu'une IA agit, quel que soit l'outil dont elle se sert.
- **Seuls les refus se gardent** (`Preferences::refus_ia`) : un droit ajouté plus tard est donc coché. Une liste illisible refuse tout. *L'inverse rouvrirait en silence ce que l'utilisateur a fermé.*
- **Sans le droit d'annuler, une IA ne défait que ce qu'une IA a fait**, et ne rétablit que ce qu'une IA a annulé (`basculer.rs::permise`). Avec ce droit, un geste de l'utilisateur qu'elle annule ne s'oublie pas à son action suivante, contrairement à ceux qu'il annule lui-même.
- **Ces cases règlent ce qui passe par Régie**, et l'écran le dit. Une IA qui touche aux fichiers par ses propres moyens suit les autorisations de son propre programme.
- **Un `lieu` donné par l'IA vaut un dossier déposé par l'utilisateur**, tant qu'il lui laisse en désigner. Ce droit se vérifie avant que le lieu n'entre, donc aussi pour une simple lecture.
- **Régie fermée se réveille sans fenêtre** quand une IA l'appelle (`ia/reveil.rs`, `appli/sommeil.rs`), et se rendort après dix minutes sans demande. Ouverte par l'utilisateur pendant ce temps, elle devient une Régie ordinaire. Porte fermée, elle repart aussitôt, et l'IA apprend pourquoi.
- **`a_faire` dit ce qui attend, et quel guide ouvrir.** L'IA n'a pas à deviner par où commencer, ni l'utilisateur à lui dire.
- **`poser_question` n'arrête rien** : la question attend à l'accueil, l'IA continue le reste et lit la réponse à son prochain `a_faire`.
- **Le guide est un seul skill, `commandes/guide/`** : `regie.md`, court, et sept sujets ouverts selon le besoin. L'extension de Claude Code est écrite dans les données de l'appli à chaque ouverture de la porte et lue sur place : elle suit les mises à jour de Régie. Les autres IA le lisent par la demande `guide`. La forme des actions vient des types (`formats/formes.rs`), jamais d'une copie.
- **« Brancher Claude Code » passe par son propre programme**, trouvé sur l'ordinateur et lancé sans interpréteur de commandes ; à défaut, l'écran donne les lignes à copier.
- **Tout est derrière un jeton au hasard**, neuf à chaque ouverture et écrit dans `porte.json`, que seul le compte de l'utilisateur peut lire (sous Windows, par les droits de son dossier). Un jeton faux ferme la connexion sans un mot, et sans trace : *un inconnu les remplirait*. *Un programme du même compte peut lire ce fichier ; il pouvait déjà lire et écrire l'atelier.*
- **Régie prouve d'abord qu'elle a ce jeton** : l'IA envoie un nombre au hasard, Régie rend sa preuve (HMAC-SHA-256, `formats/porte_ia.rs`), et le jeton et la demande ne partent qu'ensuite. *Après un arrêt brutal, `porte.json` reste, et un autre programme peut avoir pris le port : il recevrait la demande et répondrait à l'IA à la place de Régie.*
- **Seulement sur `127.0.0.1`, une connexion et une demande à la fois** : une ligne d'un million d'octets au plus, reçue en 5 s avec le salut, une ligne rendue. Limite connue : un programme de l'ordinateur peut occuper la place 5 s à chaque fois et faire attendre l'IA, sans rien lire.
- **Chaque écriture s'annonce (`ParIa`), porte la marque de l'IA et s'annule.** Un retour à une sauvegarde a son annonce à lui (`RetourParIa`) : l'historique revient avec, et n'en garde pas de ligne. Une IA a ses propres places dans l'historique, les anciennes versions, les couvertures et les sauvegardes ; dans l'historique, ce qu'elle retire ou récrit a les siennes, à part de ce qu'elle ajoute. Au-delà de dix récritures d'affilée d'un même texte, les deux plus anciennes n'en font plus qu'une ; la dernière reste entière, pour que « Annuler » rende le texte d'avant elle. *Sans cela, une IA qui boucle chasserait les actions et les textes que l'utilisateur voudrait retrouver.*
- **`lire_dossier` rend le chemin du dossier d'une vidéo**, pour que l'IA y range les images, les voix et les films qu'elle fabrique, avec ses propres droits. Régie n'écrit pas ces fichiers et ne peut pas les annuler : l'écran le dit avant d'ouvrir la porte. Refusé pour une vidéo d'un seul fichier, dont le dossier est à toutes les autres.
- **Ni jeton ni adresse de média** dans une réponse, une trace ou le journal, qui note le nom de la demande (`ia_servie`, `ia_refusee`) sans son contenu.
- **Fermer coupe tout** : l'interrupteur éteint ou Régie quittée, l'adresse s'efface et la connexion en attente est coupée. Un lot en route s'arrête entre deux actions, et ne reprend pas si la porte se rouvre aussitôt : chaque porte a son numéro. Un `porte.json` resté d'un arrêt brutal est effacé au lancement.
- **Une seule Régie tient la porte** : son verrou est dans les données de l'appli. *Deux IA qui la réveillent ensemble en lançaient deux, et la seconde, sans le dossier, remplaçait l'adresse de la première.*
- **Annuler un lot arrête d'abord ce qu'il a lancé** : chaque travail retient son lot, et relit l'ordre d'arrêt sous le verrou de l'état avant de s'inscrire. *Fini après coup, il se noterait sous un lot déjà annulé, que rien ne défait plus.*
- **Le branchement ne garde rien** : `porte.json` est relu à chaque demande. *Régie se ferme et se rouvre sans que l'utilisateur ait à relancer son IA.*
- **Deux époques de la norme sont servies**, sans réglage : jusqu'à `2025-11-25`, la conversation s'ouvre par `initialize` ; depuis `2026-07-28`, chaque demande dit sa version. La sortie standard ne porte que des réponses.
- **`crates/ia/src/outils.json` est écrit à la main**, et un essai le tient égal à `DemandeIa` : noms, champs, obligatoires, valeurs permises.

## Les langues de l'appli

Six langues : français, anglais, espagnol, italien, russe, chinois traditionnel (`LangueAppli`, crate `regie-langues`).

- **Le français est la source, écrit là où il sert** : `dit('Aucune vidéo')` dans les écrans, `dit!("Aucune vidéo")` dans le moteur. La phrase est aussi la clé de sa traduction, dans `ecrans/langue/<langue>.json` et `langues/<langue>.json`. *Une phrase changée en français n'a plus de traduction, et l'essai le dit ; un numéro ou un nom de clé laisserait l'ancienne en place.*
- **Le nombre choisit le mot** : `{0#vidéo|vidéos}` porte une forme en chinois, deux en français, en anglais, en espagnol et en italien, trois en russe. Même règle dans `ecrans/langue/dire.ts` et `langues/src/accord.rs`.
- **Un mot français à deux sens** porte une précision après une barre : `dit('En ligne¦pages')` et `dit('En ligne')` se lisent pareil en français et se traduisent à part.
- **La ponctuation se traduit aussi** : « nom : valeur », les énumérations et les nombres à virgule passent par `ecrans/langue/ponctuation.ts`.
- **La langue appartient au moteur**, dans les réglages de l'ordinateur. Au premier lancement, il prend celle du système si Régie la parle, sinon l'anglais. La fenêtre la lui demande avant de charger un écran, et se recharge quand elle change. *Les textes se lisent au chargement ; les suivre un par un toucherait chaque écran.*
- **Les dates et les nombres** viennent d'`Intl` dans les écrans, et de `chiffres.rs` dans le moteur.
- **Restent en français** : les guides et les réponses faites aux IA, avec une ligne qui leur dit la langue de l'utilisateur ; les noms des dossiers créés sur le disque ; ce que l'utilisateur a écrit et ce qui est déjà dans l'historique.
- **Ajouter ou changer une phrase** : `node verifs/langues.mjs en` liste ce qui manque en anglais, avec l'endroit où la phrase sert. `verifs/langues.test.mjs` refuse une traduction absente, en trop, ou dont les trous et les formes ne vont pas.

## La nouvelle version et les licences

- **`commandes/versions.rs` cherche** : quand l'écran demande `version`, et une fois par heure au plus, `curl` lit vers quelle adresse la page des versions renvoie. Seule une adresse exacte `…/releases/tag/va.b.c` est crue. *La réponse vient du réseau : rien d'autre que trois nombres ne doit en sortir.* La demande est notée avant de partir, *pour qu'une coupure ne la répète pas sans fin*, et toute panne se tait à l'écran (`version_non_lue` au journal). La version sortie se voit dans la barre, au-dessus de Réglages (`coquille/NouvelleVersion.tsx`).
- **Rien ne s'installe sans un clic, ou sans une IA qui le demande.** `commandes/mise_a_jour/` reçoit alors le fichier, vérifie sa signature et le nom signé avec elle, attend la fin des autres travaux, puis confie le fichier à l'appli. *Tout se télécharge avant la fermeture : Régie sert jusqu'au bout, et une coupure ne laisse rien à moitié.*
- **Le numéro de l'étiquette GitHub est la seule autorité** : les noms des fichiers s'en déduisent, sans fichier de plus à tenir. Le nom est dans la partie signée. *Une ancienne version ne se fait pas passer pour la nouvelle.*
- **Sur le Mac, `appli/remplacer.rs` échange les deux applis d'un seul geste**, après avoir contrôlé le numéro et la signature du paquet. Au moindre écart, rien n'a bougé. L'ancienne attend dans `.regie-mise-a-jour`, à côté, et s'efface à l'ouverture suivante. **Sous Windows, l'installateur s'en charge**, avec sa barre de progression et sans question.
- **Régie se ferme par le chemin habituel, et la nouvelle s'ouvre avec `--apres <numéro du programme>`** : elle attend que l'ancienne ait rendu l'atelier. Réveillée sans fenêtre par une IA, elle s'installe et ne se rouvre pas.
- **Si `appli/cle-publique.txt` est vide, ou quand Régie ne peut pas se remplacer** (ouverte depuis l'image disque, dossier protégé), le bouton ouvre la page de la version.
- **Pas la brique de mise à jour de Tauri** : elle demande une version plus récente de Tauri, une seconde bibliothèque réseau et un fichier de plus à publier. *`curl` et la recherche de version étaient déjà là ; il ne manquait que `minisign-verify`, qui ne dépend de rien.*
- **Une version se prépare avec `outils/preparer-version.sh`** ; la marche est dans [publier-une-version.md](publier-une-version.md).
- **`verifs/licences.mjs` écrit `ecrans/public/licences.txt` à chaque `npm run build`** : les briques réellement liées (`cargo metadata` depuis `regie-appli`, `package-lock.json` sans les outils de développement), les polices, les programmes livrés. Une brique sans fichier de licence reçoit le texte de `verifs/licences-types/` ; sans texte type, la construction s'arrête. *Une liste écrite à la main vieillit à la première mise à jour.*

- **Les logos des services** (`ecrans/composants/Logo.tsx`) viennent de Simple Icons, une collection dont les dessins sont sous CC0. Un logo se pose devant un nom, jamais à sa place : *un service sans logo, ou un lecteur d'écran, laisse le nom à lire.* LinkedIn a un globe, parce que son fichier officiel demande d'accepter un contrat et que Simple Icons ne le propose pas.

## Vérifier

```bash
cargo test && cargo clippy --all-targets -- -D warnings
```

```bash
npm run types && npm test && npm run ecran
```

`npm run ecran` construit d'abord les écrans et le banc : les `essais/reel-*.spec.ts` passent par les vraies commandes, sur de vrais fichiers fabriqués avec FFmpeg. Les autres jouent des réponses fixes (`essais/bancJoue.ts`) ; celles du contrôle se comptent comme dans le moteur (`essais/controleDonnees.ts`). Leurs refus et leurs crédits viennent d'`essais/motsDuMoteur.ts`, que `npm test` compare au code du moteur. *Une phrase inventée cache les défauts de la vraie : plus longue, ou écrite autrement.* `npm run ecran:charge` mesure les écrans avec 2 000 vidéos.
