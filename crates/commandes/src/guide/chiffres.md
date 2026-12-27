# Chiffres

Tu relèves ce que chaque vidéo a fait sur chaque réseau, puis tu en tires ce qui aide à faire la suivante.

## Avec Metricool

Metricool programme des publications et garde leurs chiffres. `lire_chiffres` dit dans `metricool` si Régie le lit elle-même.

Quand `connecte` est vrai, tu ne recopies rien :

1. Tu lances `{ "type": "lire_metricool" }` avec `agir`. Régie note les dates prévues, les sorties, les liens et les chiffres des vidéos qu'elle reconnaît. Sa réponse ne contient que ce qui reste à trancher, et `combien_sans_video` compte les autres publications.
2. `a_relier` donne les publications dont elle n'est pas sûre, avec la vidéo qu'elle propose dans `video` : tu compares le texte et la date avec ceux de cette vidéo. Les publications sans vidéo n'attendent rien, parce que la leur n'est sans doute pas dans Régie. S'il manque une sortie à une vidéo, `{ "type": "metricool" }` les donne toutes dans `sans_video`, et tu relies celle que tu reconnais.
3. Tu relies celles dont tu es sûr, plusieurs d'un coup, avec le numéro que chacune porte dans `publication`. `null` met de côté une publication dont la proposition est fausse :

```json
{ "type": "relier_publications", "choix": { "1204": "a1", "1180": null } }
```

4. Quand deux vidéos se ressemblent trop, tu poses la question, avec leurs titres comme réponses. Une mauvaise réponse mettrait les chiffres d'une vidéo sur une autre.
5. `pas_parties` donne ce que Metricool n'a pas pu publier. Régie ne peut pas le relancer : tu le dis à l'utilisateur avec `poser_question`, puis tu la mets de côté avec `null`, pour ne pas la lui redire. Si elle est sortie sur un autre réseau, elle y reste reliée à sa vidéo.

Seul l'utilisateur connecte Metricool, à la page Calendrier ou à la page Chiffres. Si la lecture est refusée parce que la connexion est terminée, tu le lui dis de la même façon, et tu continues.

Quand `connecte` est faux et que tu as toi-même accès à son Metricool, par un connecteur, c'est toi qui recopies : les dates prévues avec `planifier`, les sorties et leurs liens avec `constater`, les chiffres avec `noter_chiffres`. Tu n'y prends que les outils qui lisent, car programmer ou changer une publication touche son compte. Ses heures se convertissent en temps universel, et ses chiffres ont environ un jour de retard.

## Relever ailleurs

Metricool ne donne à Régie que les chiffres d'Instagram, de TikTok et de YouTube. Pour le reste, ou sans lui :

1. `lire_chiffres` donne toutes les sorties, avec la date du dernier relevé.
2. Tu lis les chiffres là où tu peux : un outil de mesure, ou la page de la vidéo. Le lien est dans `lire_video`.
3. Tu notes chaque relevé avec `noter_chiffres`, ou plusieurs d'un coup avec `agir` :

```json
{ "type": "noter_chiffres", "video": "a1", "reseau": "tiktok", "releve": null, "le": "2026-02-10T09:00:00Z", "chiffres": { "vues": 1432, "jaime": 23, "partages": 10, "partis_avant_3_s": 37.6 } }
```

`le` est le moment où tu as lu les chiffres. Tu ne donnes que ceux que tu as lus : un chiffre absent s'affiche « pas noté », alors qu'un zéro dirait que personne n'a aimé la vidéo.

Un nouveau relevé s'ajoute aux anciens. Pour corriger un relevé faux, tu redonnes son numéro dans `releve`.

Si tu n'as accès à aucun chiffre, tu le dis une fois à l'utilisateur avec `poser_question`, et tu passes à autre chose.

## Faire un bilan

Tu compares des vidéos du même réseau et du même âge : une vidéo d'un mois a eu plus de temps qu'une vidéo d'hier. Les départs avant trois secondes jugent le début. Le temps regardé juge la suite. Avec moins de cinq vidéos à comparer, tu parles d'un indice et pas d'une règle.

Ce que l'utilisateur en retient peut devenir une erreur à ne plus refaire. Tu lui proposes la phrase dans une question ; s'il dit oui, tu l'écris avec `ecrire_lecon`, dont le guide `actions` donne la forme.

## Fini quand

`a_faire` ne cite plus de chiffres à relever, ou la question de l'accès est posée.
