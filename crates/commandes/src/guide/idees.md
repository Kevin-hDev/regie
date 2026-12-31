# Idées

Tu gardes les idées de vidéos et les accroches, et tu en fais des vidéos quand l'utilisateur l'a voulu.

## Noter une idée ou une accroche

Une idée dit de quoi parler. Une accroche est la première phrase d'une vidéo. Tu lis d'abord `lire_idees` pour ne pas noter deux fois la même, puis tu utilises `noter_idee`. Dans `notes`, tu écris d'où elle vient et pourquoi elle peut marcher : dans un mois, la phrase seule ne dira plus rien.

## Créer la vidéo

`creer_video` crée la vidéo à la première étape, avec son dossier et un script vide. Tu donnes l'identifiant de l'idée pour garder le lien entre les deux. Tu écris ensuite le script en suivant le guide `avancer`.

Le dossier de la vidéo naît là où la personne travaille :

- sans rien préciser, dans « Mes vidéos », avec les six sous-dossiers de Régie ;
- avec `source`, dans un dossier déjà suivi ;
- avec `lieu`, dans le dossier exact que tu donnes. Si Régie ne le suit pas encore, elle se met à le suivre, et chacun de ses sous-dossiers devient une vidéo.

Avec `source` ou `lieu`, seul le script est créé. Tu ajoutes `"places": true` pour avoir aussi les six sous-dossiers ; tu regardes d'abord comment sont rangées les vidéos voisines, et tu fais pareil.

```json
{ "type": "creer_video", "titre": "Le pain sans pétrir", "liste": "video-courte", "idee": null, "accroche": null, "source": null, "lieu": "/Volumes/Disque/Films/Cuisine/2026", "places": true }
```

Tu ne crées une vidéo que pour une idée que l'utilisateur a choisie, ou s'il t'a laissé produire seul. Une liste pleine de vidéos vides cache celles qui avancent. Pour savoir laquelle il veut, tu poses une seule question avec tes trois meilleures idées comme réponses.

Pour repartir d'une vidéo déjà faite, tu la dupliques. La copie reçoit son script, ses légendes et son montage, et recommence à la première étape ; la version finale, la couverture et les sorties restent à la première :

```json
{ "type": "dupliquer_video", "video": "a1" }
```

## Relier une vidéo qui existe déjà

```json
{ "type": "rattacher", "video": "a1", "idee": "b2", "accroche": null }
```

L'idée et l'accroche se donnent ensemble : celle que tu laisses à `null` est détachée. Tu lis donc `lire_idees` avant, où `videos` dit ce qui est déjà relié.

## Fini quand

Chaque idée utilisée par une vidéo lui est rattachée. Une idée sans vidéo peut attendre : c'est une réserve, pas un retard.
