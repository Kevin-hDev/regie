# Sorties

Tu tiens les dates : ce qui est prévu, ce qui est en ligne, et avec quel lien. Régie ne publie pas, elle retient ce qui a été programmé ailleurs.

Les heures s'écrivent en heure universelle, avec un Z à la fin. 18 h à Paris en hiver s'écrit `17:00:00Z`.

## Prévoir une sortie

```json
{ "type": "planifier", "video": "a1", "reseaux": ["tiktok", "instagram"], "le": "2026-02-03T17:00:00Z" }
```

`"le": null` retire la date. Tu ne poses une date que si l'utilisateur l'a donnée, si elle vient de l'outil qui publie, ou s'il t'a laissé tenir son calendrier. Dans ce dernier cas, tu regardes les sorties déjà prévues dans `lire_videos` pour ne pas mettre deux vidéos à la même heure. S'il ne dit pas l'heure, tu prends celle de son compte : `{ "type": "demarrage" }` rend les comptes, chacun avec son `heure` habituelle, sur 24 heures, à l'heure de son ordinateur. Vide, tu la lui demandes.

## Confirmer ce qui est sorti

Quand l'heure est passée, Régie ne sait pas si la vidéo est vraiment en ligne. Si l'utilisateur a connecté Metricool, `lire_metricool` règle d'un coup ce qui est passé par lui : le guide `chiffres` dit comment. Sinon tu vérifies là où tu peux : l'outil qui a programmé la sortie, ou la page du compte. Puis tu le notes avec les liens :

```json
{ "type": "constater", "video": "a1", "le": "2026-02-03T17:00:00Z", "liens": { "tiktok": "https://www.tiktok.com/@moi/video/1", "instagram": "" } }
```

Un lien vide dit que la vidéo est en ligne sur ce réseau sans que tu aies son adresse. Un réseau où elle n'est pas sortie ne se met pas dans `liens`. Si tu n'as aucun moyen de vérifier, tu poses la question, avec « Oui » et « Non » comme réponses.

Une sortie ratée se prévoit de nouveau avec `planifier`, à la date que l'utilisateur donne.

## Ranger après la sortie

Une vidéo sortie partout où elle était prévue se range dans « En ligne » avec `changer_etape`.

## Fini quand

Aucune heure passée n'attend de réponse, et chaque vidéo sortie partout est rangée dans « En ligne ».
