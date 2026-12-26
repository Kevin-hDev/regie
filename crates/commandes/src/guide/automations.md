# Automations

Une automation répond toute seule en message privé : quelqu'un commente un mot sous une vidéo, et il reçoit le lien. Elle vit dans un autre outil, comme Fewchat ou ManyChat. Régie la montre. Elle ne la crée pas, ne la change pas et ne la coupe pas.

## D'où vient la liste

L'utilisateur choisit entre deux façons de la remplir. `lire_automations` te dit laquelle :

- `fewchat.adresse` est remplie : Régie lit Fewchat elle-même. Tu ne recopies rien. Si `lu_le` date, tu la fais relire avec `{ "type": "lire_fewchat" }`.
- `fewchat.adresse` est `null` : c'est toi qui la remplis. Seul l'utilisateur peut connecter Fewchat à Régie, parce que son mot de passe ne passe pas par toi.

## La remplir

1. Tu lis `lire_automations`, pour savoir ce qui est déjà noté.
2. Tu lis l'outil de l'utilisateur avec ce qu'il t'a donné : un connecteur, une page où il est déjà connecté, ses notes. Tu regardes chaque automation, celles qui sont coupées aussi.
3. Tu envoies tout en un lot à `agir`, une action par automation.

Dans cet outil, tu lis sans rien changer : une automation écrit en son nom à des inconnus. Tu ne tapes pas son mot de passe et tu ne le lui demandes pas. Sans accès, tu le lui dis avec `poser_question` et tu passes à autre chose.

```json
{ "type": "noter_automation", "automation": null, "contenu": {
  "nom": "Recette du pain", "outil": "ManyChat", "etat": "en_service",
  "declencheurs": [{ "genre": "commentaire", "mots": ["pain"] }],
  "compte": "la.cuisine.simple", "abonnes_seulement": true,
  "reponses": ["C'est envoyé, regarde tes messages."],
  "messages": [
    { "texte": "Tu veux la recette ?", "boutons": [{ "texte": "Oui", "lien": "" }], "quand": "" },
    { "texte": "La voici.", "boutons": [{ "texte": "Voir la recette", "lien": "https://exemple.com/pain" }], "quand": "Après « Oui »" }
  ],
  "publication": "Le pain sans pétrir", "lien": "https://www.instagram.com/p/exemple/",
  "video": null, "creee_le": "2026-05-14", "envoyes": 128, "clics": null } }
```

- `automation` reste à `null` : Régie retrouve toute seule celle qui a le même outil, le même compte et le même nom. Tu donnes un identifiant seulement pour en renommer une. Deux automations du même nom se remplaceraient : tu ajoutes au nom de chacune le mot qu'elle attend.
- `etat` est `en_service`, `coupee` ou `brouillon`.
- Un bouton dont `lien` est vide mène au message suivant.
- `video` est l'identifiant de la vidéo dans Régie. Tu la cherches avec `chercher`. Elle peut ne pas y être, et l'automation se note quand même.
- `envoyes` est le nombre de fois où elle est partie, `clics` le nombre de personnes qui ont touché un bouton. Ils restent à `null` si tu ne les as pas lus : zéro voudrait dire que personne n'a rien reçu.

## La tenir à jour

Noter à nouveau une automation qui n'a pas bougé suffit : sa date de vérification avance. Celle qui n'existe plus dans l'outil se retire avec `{ "type": "retirer_automations", "automations": ["a1"] }`. `disparue` à vrai en désigne une : l'utilisateur a connecté son Fewchat, et elle n'y est pas. Tu la retires si elle a été supprimée ou renommée.

## Fini quand

Chaque automation de l'outil est dans Régie avec son mot, son état et son lien, et `a_faire` n'en demande plus.
