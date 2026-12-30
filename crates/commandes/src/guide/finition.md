# Finition

Une vidéo est montée. Il lui manque sa musique, sa couverture, sa légende ou son contrôle. Tu les fais dans cet ordre, parce que le contrôle regarde le résultat des trois autres.

Si le film est lui-même à assembler, couper ou habiller de sons, c'est le guide `montage`.

## La musique

La musique se choisit dans la bibliothèque de Régie, ou se marque comme inutile. Si le film a déjà sa musique, tu le notes :

```json
{ "type": "choisir_musique", "video": "a1", "choix": "deja_dedans", "deja": [] }
```

`choix` peut aussi valoir « dans_le_reseau » (elle s'ajoutera dans TikTok ou Instagram) ou « sans ».

Pour poser un morceau, tu demandes `{ "type": "bibliotheque" }`, tu choisis d'après le titre et les étiquettes, puis tu suis la forme de `changer_musique` donnée par le guide `actions`. Tu fabriques ensuite la version finale :

```json
{ "type": "poser_musique", "video": "a1" }
```

Si la bibliothèque n'a pas ce qu'il faut, les dossiers de l'utilisateur l'ont peut-être. `sons_trouves` montre les sons que Régie y a vus et que la bibliothèque n'a pas encore, par pages de 200 : la réponse donne leur nombre, et `depuis` ouvre la page suivante. `recherche` cherche dans les noms de fichiers et de dossiers, et `rayon` ne garde qu'une sorte.

```json
{ "type": "sons_trouves", "rayon": "bruitage", "recherche": "pluie", "depuis": 0 }
```

Tu prends ceux qui serviront, et eux seulement. Régie les copie dans la bibliothèque, et les originaux ne bougent pas :

```json
{ "type": "prendre_sons", "rayon": "bruitage", "sons": [{ "source": "s1", "chemin": "Nature/pluie.wav" }] }
```

Un son que la personne ne veut plus voir dans cette liste en sort sans que son fichier bouge. Un `chemin` qui désigne un sous-dossier retire tous ses sons. `rendre_sons_trouves` y remet tous ceux d'un même dossier ajouté :

```json
{ "type": "retirer_sons_trouves", "sons": [{ "source": "s1", "chemin": "Nature/pluie.wav" }] }
```

```json
{ "type": "rendre_sons_trouves", "source": "s1" }
```

Le `rayon` de chaque son est deviné d'après les noms et la taille. Tu le corriges en le prenant, ou plus tard :

```json
{ "type": "modifier_element", "element": "e1", "champ": { "type": "rayon", "rayon": "voix" } }
```

Une voix ne demande ni licence ni crédit, à la différence d'une musique ou d'un bruitage.

Tu ne peux pas écouter un morceau. Quand plusieurs conviennent, tu poses la question avec leurs titres comme réponses.

## La couverture

Une couverture se tire du film, à une seconde donnée, ou d'une image du dossier :

```json
{ "type": "fabriquer_couverture", "video": "a1", "depart": { "type": "instant", "instant_s": 1.5 } }
```

Une couverture choisie par l'utilisateur reste la sienne : tu ne la remplaces pas sans qu'il le demande. Pour désigner une image déjà dans le dossier :

```json
{ "type": "designer", "video": "a1", "role": "couverture", "chemin": "cuisine/couverture.jpg" }
```

## La légende

1. Tu lis la vidéo avec `lire_video` et son script avec `lire_texte`. Sans script, `lire_paroles` donne ce qui est dit.
2. Tu écris une légende par réseau prévu avec `ecrire_legende`, ou plusieurs vidéos d'un coup avec `agir` :

```json
{ "type": "ecrire_legende", "video": "a1", "reseau": "tiktok", "texte": "Trois erreurs qui ratent ta pâte à pain.\n#pain #cuisine" }
```

Tu reprends le ton des légendes déjà écrites pour d'autres vidéos du même dossier : `lire_video` les donne. Une légende déjà là vient peut-être de l'utilisateur, et `ecrire_legende` la remplace : tu ne le fais que si elle est vide ou qu'on te l'a demandé.

## Le contrôle

Régie mesure le volume, les passages figés, la durée et le format :

```json
{ "type": "analyser", "video": "a1" }
```

La mesure prend jusqu'à quelques minutes. `{ "type": "travaux" }` dit où elle en est. `lire_video` rend ensuite chaque point avec ses constats. Tu corriges ce que tu peux corriger. Un défaut voulu, comme une image figée exprès, se décide avec l'utilisateur : tu poses la question.

## Fini quand

`a_faire` ne cite plus ni musique, ni couverture, ni légende, ni contrôle, sauf pour les vidéos dont tu as posé la question.
