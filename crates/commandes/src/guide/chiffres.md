# Chiffres

Tu relèves ce que chaque vidéo a fait sur chaque réseau, puis tu en tires ce qui aide à faire la suivante.

## Relever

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
