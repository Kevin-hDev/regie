# Architecture

Régie suit des vidéos du tournage à la publication. Tout reste sur l'ordinateur de l'utilisateur, dans des fichiers simples.

## Les morceaux

```
crates/formats/     les données et la liste fermée des actions ; ne touche ni au disque, ni à l'écran
crates/commandes/   tout ce que fait l'appli, sans Tauri ni écran
crates/appli/       la fenêtre Tauri : fait passer les actions, sert les médias, ouvre les dialogues
crates/banc/        jamais livré : les vraies commandes derrière une adresse locale, pour essayer les écrans dans un navigateur
ecrans/             React ; plateforme/ est la seule porte vers le reste
ecrans/plateforme/contrat/   types et limites, fabriqués avec `cargo test -p regie-formats` ; ne se modifie pas à la main
essais/             Playwright, contre le banc
exemple/            les vidéos de l'exemple, embarquées dans l'appli ; se refont avec `node verifs/fabriquer-exemple.mjs`
verifs/             contrôles du dépôt
```

Les dépendances vont dans un seul sens : écrans → appli → commandes → formats.

## Une seule porte

```rust
pub struct Lieux {
    /// Réglages de l'ordinateur, cache et journal.
    pub donnees: PathBuf,
    /// Où proposer le premier atelier.
    pub personnel: PathBuf,
}
pub struct Programmes { pub ffmpeg: Option<PathBuf>, pub ffprobe: Option<PathBuf> }

impl Regie {
    pub fn ouvrir(lieux: Lieux, programmes: Programmes, version_appli: &str) -> Result<Self, Erreur>;
    /// Vérifie la demande, l'exécute, rend la réponse qui porte le même nom.
    pub fn agir(&self, action: Action) -> Result<Reponse, Erreur>;
    /// Un dossier ou des fichiers que l'utilisateur vient de choisir ou de déposer. Rend les `lieu` à redonner dans une action.
    pub fn autoriser(&self, lieux: &[PathBuf]) -> Result<Vec<String>, Erreur>;
    /// Le fichier derrière une adresse de média, ou un refus.
    pub fn media(&self, adresse: &str) -> Result<PathBuf, Erreur>;
    /// Le chemin réel de ce que l'utilisateur veut montrer ou glisser dehors : fichier d'une vidéo, morceau ou preuve de la bibliothèque.
    pub fn montrable(&self, cible: &Cible) -> Result<PathBuf, Erreur>;
    pub fn ecouter(&self, oreille: Box<dyn Fn(Evenement) + Send + Sync>);
    /// Arrête les travaux, attend leur fin (5 s au plus), rend le verrou.
    pub fn fermer(&self);
}
```

`Regie` se partage entre fils (`Send + Sync`). La fenêtre, le banc et la porte des IA appellent cette même fonction `agir`. *Une commande par action obligerait à recopier chaque signature côté écran.*

Quatre gestes n'y passent pas, parce qu'ils appartiennent à la machine : choisir un dossier, montrer un fichier, glisser un fichier dehors, ouvrir un lien `https`.

### Vue des écrans

`ecrans/plateforme/plateforme.ts` a deux réalisations, `fenetre.ts` et `banc.ts`, choisies au démarrage selon la présence de Tauri.

```ts
type Donnees<T extends Action['type']> = Extract<Reponse, { type: T }>['donnees'];

interface Plateforme {
  agir<T extends Action['type']>(action: Extract<Action, { type: T }>): Promise<Donnees<T>>; // rejette une ErreurRegie
  ecouter(oreille: (evenement: Evenement) => void): () => void;
  media(adresse: string): string;
  choisirDossier(): Promise<string | null>; // un `lieu` déjà autorisé
  quandDepot(oreille: (lieux: string[]) => void): () => void;
  montrer(cible: Cible): Promise<void>;
  glisser(cibles: Cible[]): Promise<void>;
  ouvrirLien(adresse: string): Promise<void>;
}
```

| Geste | Fenêtre (Tauri) | Banc (`http://127.0.0.1:<port>`) |
|---|---|---|
| `agir` | commande `agir { action }` | `POST /agir`, l'action en JSON ; 200 et la `Reponse`, ou 400 et l'`Erreur` |
| `ecouter` | événement `regie` | `GET /evenements` (flux d'événements du navigateur) |
| `media` | `convertFileSrc(adresse, 'regie')` | `/m/<jeton>`, avec plages d'octets |
| `choisirDossier` | commande `choisir_dossier` | `POST /choisir` : rend le dossier donné au lancement du banc (`--choix`) |
| `quandDepot` | événement de dépôt de Tauri, passé par `autoriser` | `POST /deposer`, appelé par les essais ; annoncé dans le flux d'événements |
| `montrer`, `glisser`, `ouvrirLien` | commandes `montrer`, `glisser`, `ouvrir_lien` | `POST /geste` : noté, relu par les essais avec `GET /gestes` |

**Adresse de média** : `m/<jeton>`, le jeton étant fabriqué par `commandes` pour un fichier précis et gardé en mémoire (20 000 au plus, les plus anciens retirés). L'écran n'y voit aucun chemin et ne peut pas en inventer. La fenêtre et le banc y ajoutent leur début d'adresse et servent des plages d'octets, par morceaux de 1 Mo. Demandé sans plage, un fichier part entier jusqu'à 64 Mo, et est refusé (413) au-delà : le couper le tronquerait sans le dire.

## Sur le disque

L'atelier, un dossier visible choisi par l'utilisateur :

```
atelier.json              FicheAtelier : étapes, sources ; 32 Mo au plus
fiches/<id>.json          Fiche : une par vidéo ; 16 Mo au plus, et 256 Mo pour toutes
textes/<id>/<cle>/<version>.txt    20 versions par texte ; <cle> = empreinte du chemin
historique/<id>.json      une par action annulable, 100 au plus
Videos/                   une source, créée quand on y copie le premier fichier
.verrou
```

Les fiches ne sont pas dans `videos/` : sur un disque qui ne distingue pas les majuscules, ce serait le même dossier que `Videos/`.

L'ordinateur, dans `Lieux::donnees` : `reglages.json` (emplacement de l'atelier et des sources), `cache/` (5 Go au plus, les plus anciens retirés d'abord), `journal.jsonl` (5 Mo au plus), `intention-<atelier>.json` (ce qu'on est en train d'écrire, relu après une coupure ; gardé hors de l'atelier pour qu'un autre ordinateur ne le rejoue pas).

L'exemple, dans `Lieux::donnees` lui aussi :

```
exemple/exemple-regie.json    la marque : chaque fichier posé, sa taille et son empreinte
exemple/Regie/                son atelier
exemple/Potager au balcon/    sa source
exemple/ordinateur/           ses propres réglages, le temps de le fabriquer
exemple-garde/<date>/         ce que l'utilisateur y avait mis, ou remplacé
```

`reglages.json` porte un champ `exemple` : ses sources quand on y est, rien sinon. Il dit seul si on est dans l'exemple. L'atelier et les sources de l'utilisateur restent à côté, intacts. *Écraser ces champs puis les rétablir perdrait l'atelier de l'utilisateur à la première coupure.*

- **Entrer** : la marque, les fichiers, l'atelier et ses fiches, puis `reglages.json`. Coupé avant ce dernier, on n'est pas dedans, et le démarrage suivant efface le reste.
- **Sortir** : `reglages.json`, puis l'effacement. Coupé entre les deux, le démarrage suivant finit d'effacer.

## Règles

1. **Écrire** : fichier à côté, `sync_all`, renommage, dans `ecriture.rs` seulement. Un lot de fiches se note d'abord en entier dans l'intention, puis ne vide le cache du disque qu'une fois, à la fin. Ce que Régie ne saurait pas relire ne s'écrit pas : l'action est refusée avant la première écriture. Une fois le fichier en place, un ménage qui échoue (rendre le nom durable, retirer les actions ou les versions en trop) se note au journal, et l'action est réussie. *Dire « raté » ferait effacer, ou refaire, ce qui est écrit.* Une action coupée en route se finit dans `Etat::atelier`, par où passent toutes les actions, avant que la suivante lise quoi que ce soit. *Sinon elle calcule sur une mémoire en retard, et une vidéo change sans l'autre.* Un fichier réécrit garde ses droits, sa date de création (Mac et Windows) et ses étiquettes (Mac) : `identite.rs`.
2. **Révision** : une fiche est relue juste avant d'être écrite. Si sa révision a changé, la modification est reposée sur la version du disque quand elle porte sur autre chose ; sinon l'erreur est `change_ailleurs`.
3. **Annuler** : une action garde l'état d'avant et l'empreinte de l'état d'après. Elle ne s'annule que si rien n'a changé depuis. L'annulation la retire de l'historique. Elle ne touche qu'à des textes : celui qu'elle remplace est d'abord gardé dans `textes/`, et celui qu'elle efface doit être encore vide. La liste montre toujours la plus récente, quoi qu'elle pèse, puis les autres tant qu'elles tiennent ensemble dans 128 Mo. *Une action sur des milliers de vidéos pèse des centaines de Mo.*
4. **Chemins** : relatif, sans `..`, résolu liens compris, puis comparé à la source ou à l'atelier. Un dossier jamais passé par `autoriser` est refusé. L'atelier peut venir de quelqu'un d'autre : chacun de ses morceaux passe par `chemins::morceau`, qui refuse un lien ou une autre sorte de fichier ; seule la racine peut être un lien, puisque l'utilisateur l'a choisie.
5. **Fichiers de l'utilisateur** : jamais modifiés, sauf un texte qu'il modifie dans l'appli. Un seul endroit efface un dossier entier, `exemple/effacer.rs` : il ne reçoit aucun chemin, ne suit aucun lien et refuse un dossier sans marque. Il n'efface que ce que Régie a écrit : dans l'atelier de l'exemple, ce qui porte la place et le nom exacts d'un de ses fichiers ; à côté des vidéos, les fichiers de la marque restés tels quels, les textes de la marque même retouchés, et les textes vides ; partout, les fichiers du système (`.DS_Store`…). Tout le reste part dans `exemple-garde/`, `Videos/` compris, et l'appli dit où. *L'utilisateur a pu supprimer l'original depuis.*
6. **Lecture tolérante** : champ inconnu ignoré, champ manquant rempli par défaut, fichier illisible mis de côté et signalé. Une `version` plus récente que l'appli : lecture seule, et on le dit. Un fichier de l'atelier ou un texte se lit par `chemins::lire_borne` : fichier ordinaire vérifié avant de l'ouvrir, et taille bornée. Une fiche, `atelier.json` ou une action de l'historique qui dépasse ce que Régie peut écrire (`formats/verifier.rs`) compte pour illisible : signalée ou passée, jamais écrasée.
7. **Programmes** : arguments en liste, durée bornée, arrêtables, `-nostdin -protocol_whitelist file,pipe`.
8. **Travaux longs** : tous dans un même registre, qui sait les arrêter et attendre leur fin.
9. **Erreurs** : une phrase simple qui dit pourquoi et quoi faire. Le détail va au journal, avec l'identifiant de l'opération, sans chemin ni nom de fichier.
10. **Écrans** : chaque zone a ses quatre états (vide, en cours, en erreur, avec contenu). Tout se fait au clavier.

## Vérifier

```bash
cargo test && cargo clippy --all-targets -- -D warnings
```

```bash
npm run types && npm test && npm run ecran
```

`npm run ecran` construit d'abord les écrans et le banc : les `essais/reel-*.spec.ts` passent par les vraies commandes, sur de vrais fichiers fabriqués avec FFmpeg. Les autres jouent des réponses fixes (`essais/bancJoue.ts`). `npm run ecran:charge` mesure les écrans avec 2 000 vidéos.
