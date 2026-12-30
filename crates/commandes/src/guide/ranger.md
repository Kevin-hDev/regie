# Tout ranger

Chaque vidéo a sa place : une étape de fabrication, « En ligne » ou « Abandonnée ». Tu vides « À trier ».

## Classer les vidéos à trier

1. Tu demandes `lire_videos` avec l'étape « À trier », page par page. Chaque vidéo arrive avec son `source` et son `dossier`. `etapes` donne le nom de toutes les étapes. Chaque `source` est un dossier que l'utilisateur a ajouté, souvent un projet à part, et il peut n'en regarder qu'un à la fois : tu ranges l'un après l'autre, sans reprendre dans l'un les habitudes de l'autre.
2. Tu décides d'après le nom du dossier. C'est l'utilisateur qui l'a choisi, et il dit souvent tout :

   | Dossier | Étape |
   |---|---|
   | « publiées », « en ligne », « sorties », « done » | « En ligne » |
   | « prêtes », « planifiées », « à publier » | la dernière étape de sa liste : la vidéo passe alors dans « Prêtes » |
   | « en cours », « montage », « brouillons » | l'étape de fabrication du même sens |
   | « abandonnées », « archives », « vieux » | « Abandonnée » |

3. Quand le nom ne dit rien, tu regardes ce que contient la vidéo avec `lire_video` : une vidéo finie avec sa couverture et sa légende est à la dernière étape ; un script seul est à la première. Tu n'as pas besoin de regarder le film.
4. Tu ranges tout un groupe d'un coup avec `changer_etape`, qui prend une liste de vidéos.
5. Ce qui reste douteux va à l'étape la moins avancée des deux. Une vidéo rangée trop tôt revient dans la liste de travail, alors qu'une vidéo rangée trop tard disparaît de la vue. Si tout un dossier est douteux, une seule question suffit pour le dossier.

Une vidéo rangée en ligne sans date garde sa sortie vide. Quand tu connais la date et le réseau, tu les notes en suivant le guide `sorties`.

## Ajouter un dossier de vidéos

Régie lit les dossiers là où ils sont, sans rien déplacer. Tu regardes d'abord ce qu'elle y trouverait, puis tu l'ajoutes :

```json
{ "type": "examiner_source", "lieu": "/Volumes/Disque/Films/Cuisine", "decoupe": null }
```

`decoupe` vaut « dossier » quand chaque vidéo a son dossier, « fichier » quand les films sont tous ensemble. Tu reprends celle de l'examen, sauf si les titres trouvés sont manifestement faux. `ignores` écarte des dossiers qui ne contiennent pas de vidéos à suivre, comme des plans bruts ou des essais.

```json
{ "type": "ajouter_source", "lieu": "/Volumes/Disque/Films/Cuisine", "nom": "Cuisine", "decoupe": "dossier", "ignores": ["rushs"] }
```

`usage` dit ce que Régie fait du dossier. Tu le laisses de côté, ou tu mets « videos », pour des vidéos à suivre, podcasts compris. Tu mets « sons » pour un dossier de musiques, de bruitages ou de voix qui servent dans les vidéos : Régie n'en fait aucune vidéo, et les propose dans la bibliothèque (guide `finition`). Quand il n'y a que des sons, l'examen dit combien. Si rien ne montre à quoi ils servent, tu poses la question, parce que « videos » ferait une vidéo de chaque son.

```json
{ "type": "ajouter_source", "lieu": "/Volumes/Disque/Sons", "nom": "Sons", "decoupe": "fichier", "usage": "sons", "ignores": [] }
```

## Où naissent les nouvelles vidéos

Dans un projet ajouté en « dossier », une nouvelle vidéo est rangée dans son sous-dossier « Vidéos de Régie », pour que la racine reste lisible. Si la personne en veut un autre, tu donnes l'identifiant du projet et le dossier, qui doit exister et que Régie lit (le projet lui-même compris) :

```json
{ "type": "choisir_dossier_des_nouvelles", "source": "s1", "lieu": "/Volumes/Disque/Films/Cuisine/Montages" }
```

`source` vaut `null` pour les vidéos sans projet. `lieu` à `null` revient au dossier d'origine. Les vidéos déjà là ne bougent pas.

## Mettre Régie dans un projet

Régie a son propre dossier : ses notes, « Mes vidéos » et « Bibliothèque ». La personne peut le vouloir à côté de son travail. Tu donnes le dossier où le mettre, et il y arrive en entier, sous le même nom :

```json
{ "type": "deplacer_atelier", "lieu": "/Volumes/Disque/Films" }
```

Les dossiers de vidéos ajoutés ne bougent pas. Pour revenir en arrière, tu redonnes l'ancien endroit : ce déplacement n'est pas dans l'historique. Vers un autre disque, Régie refuse, et c'est à la personne de le faire à la main.

## Ajouter une police

L'utilisateur peut écrire les textes de ses montages dans ses propres polices. `lire_polices` donne celles que Régie a déjà. Tu en ajoutes une avec son fichier .ttf, .otf ou .woff2, que Régie copie chez elle ; `retirer_police` l'enlève, et ça s'annule :

```json
{ "type": "ajouter_police", "lieu": "/Volumes/Disque/Polices/jardin.ttf" }
```

## Un fichier a disparu ou changé de place

- Un seul film manque : `lire_video` montre les fichiers encore là. S'il y en a un autre à montrer, tu utilises `montrer_version`.
- Tout un dossier manque : il a été déplacé, ou le disque est débranché. Si tu trouves le nouvel emplacement, tu le donnes à Régie. Sinon, tu poses la question.

```json
{ "type": "retrouver_source", "source": "s1", "lieu": "/Volumes/Disque/Films/Cuisine 2026" }
```

## Fini quand

`a_faire` ne parle plus de vidéos à trier ni de fichiers disparus, ou il ne reste que celles dont tu as posé la question.
