# Régie

[English](README.md) · Français · [Le site](https://kevin-hdev.github.io/regie/fr/)

Régie suit tes vidéos courtes, du premier script jusqu'au jour où elles sortent. Tu lui montres le dossier où sont tes vidéos : elle les affiche avec leur script, leur couverture, leur légende et leur musique, et dit ce qui manque à chacune avant de la publier.

![L'accueil de Régie, avec le projet d'exemple](docs/images/accueil.webp)

C'est une application gratuite pour Mac et Windows. Elle parle français, anglais, espagnol, italien, russe et chinois traditionnel, et prend la langue de ton ordinateur à la première ouverture. Tes fichiers restent dans leurs dossiers : Régie ne les déplace pas, ne les renomme pas, et n'a ni compte ni serveur.

## L'installer

**Sur Mac** (puce Apple, macOS 14 ou plus récent)

1. Télécharge le fichier `.dmg` de la [dernière version](https://github.com/Kevin-hDev/regie/releases/latest), ouvre-le, puis glisse Régie dans Applications.
2. Ouvre Régie. macOS refuse la première fois, parce que l'application n'est pas signée par un compte Apple payant.
3. Va dans Réglages Système, Confidentialité et sécurité, descends jusqu'au message sur Régie, puis clique sur « Ouvrir quand même ». Ce bouton disparaît au bout d'une heure : s'il n'y est plus, rouvre Régie. Cette étape ne se fait qu'une fois.

**Sur Windows** (64 bits, Windows 10 ou 11)

1. Télécharge le fichier `.exe` de la [dernière version](https://github.com/Kevin-hDev/regie/releases/latest), puis ouvre-le.
2. Windows affiche un avertissement, pour la même raison. Clique sur « Informations complémentaires », puis sur « Exécuter quand même ».

Les versions suivantes s'installent d'un clic : leur numéro apparaît en bas à gauche, Régie se ferme, puis se rouvre à jour.

Pour lire les paroles, il faut un processeur de 2013 ou plus récent (AVX2).

Au premier lancement, choisis le dossier de tes vidéos. Pour regarder avant de lui montrer tes fichiers, essaie le projet d'exemple : sept petites vidéos de jardinage et un script.

## Ce qu'elle fait

- **Voir où en est chaque vidéo.** Les étapes sont les tiennes, et tu décides de ce qu'il faut avoir pour passer à la suivante.
- **Finir une vidéo.** Tu poses une musique, tu règles les volumes et les fondus, tu choisis la couverture et tu écris la légende. La version finale est un nouveau fichier, à côté du tien.
- **Travailler sur plusieurs vidéos à la fois.** Chacune s'ouvre dans son onglet, même si elles viennent de dossiers différents, et tu retrouves tes onglets en rouvrant Régie.
- **La vérifier avant de la publier.** Régie mesure la vidéo : une image restée figée, un son trop bas, une taille ou une durée que le réseau refuse. Elle dessine aussi sur l'image la place des boutons de TikTok ou d'Instagram, pour que tu voies le texte qu'ils cacheront.
- **Lire ce qui est dit.** Elle écoute tes vidéos sur ton ordinateur, te laisse corriger les phrases et en fait des sous-titres. Ce modèle d'écoute se télécharge une fois, il pèse 1,6 Go.
- **Garder tes musiques et leurs licences.** La capture ou la facture qui prouve ton droit reste avec le morceau. Le jour d'une réclamation, tu les exportes ensemble. Régie affiche aussi les musiques, les voix et les bruitages qu'elle trouve dans tes dossiers.
- **Noter ses idées, ses dates de sortie et ses chiffres.** Tu notes les vues toi-même, ou tu connectes ton Metricool : Régie y lit les dates, les liens et les chiffres de tes vidéos, sans rien y changer.
- **Voir tes réponses automatiques.** Quelqu'un commente un mot et reçoit ton lien en message privé : la liste montre chaque mot, le message qui part et le lien. Ton IA la remplit, avec Fewchat, ManyChat ou un autre outil, ou bien Régie lit ton Fewchat elle-même. Elle montre, sans rien créer ni couper.
- **Monter une vidéo.** Tu coupes et tu ranges tes plans, puis tu ajoutes des textes, des sous-titres écrits d'après la voix, des transitions, de la musique et des bruitages. Régie l'exporte en MP4 sans toucher à tes fichiers.
- **Revenir en arrière.** Ce que tu changes s'annule dans l'historique. Régie copie aussi ses notes une fois par jour, et tu peux revenir à l'une de ces sauvegardes. Tes vidéos et tes musiques, elles, ne sont pas copiées.
- **Alléger, convertir, passer une vidéo en vertical**, ou envoyer des fichiers à ton téléphone par le Wi-Fi en scannant un code.

![Une vidéo ouverte : l'image, les retours à traiter, et le son sur la ligne de temps](docs/images/video.webp)

![Un montage ouvert : les styles de texte, la vidéo, et ses plans sur la ligne de temps](docs/images/montage.webp)

Elle ne publie rien à ta place. Son thème est sombre au départ ; tu peux le passer en clair, ou lui faire suivre celui de l'ordinateur.

## Avec une IA

Une IA installée sur ton ordinateur, comme Claude Code, peut faire dans Régie ce que tu y fais : trier les vidéos, écrire un script ou une légende, poser une musique, noter une date ou des chiffres. Elle peut aussi travailler un montage : le couper et le ranger, y poser des textes, des sous-titres, des transitions et des bruitages, en regarder des images, et l'exporter. Cet accès est fermé tant que tu ne l'ouvres pas dans Réglages, « IA ». Ensuite, même quand Régie est fermée, elle se réveille sans fenêtre si ton IA l'appelle.

Au même endroit, douze cases disent ce que ton IA a le droit de faire : écrire des textes, mettre des fichiers à la corbeille, revenir à une sauvegarde, changer les réglages. Elles sont toutes cochées au départ. Quand tu en décoches une, Régie refuse le geste et dit pourquoi à l'IA, qui ne peut pas recocher la case elle-même. Ces cases règlent ce qui passe par Régie : une IA qui ouvre elle-même les fichiers de ton ordinateur n'est pas retenue par elles.

Quand elle hésite, l'IA te laisse une question dans l'accueil et passe à la vidéo suivante. Tu retrouves ce qu'elle a changé dans l'historique, où un lot de cent changements s'annule d'un geste. Vider l'historique ou les anciennes versions, en revanche, ne s'annule pas : décoche cette case si tu veux le garder pour toi. Elle ne publie rien, et ce qu'elle jette va dans la corbeille. Les fichiers qu'elle dépose elle-même dans un dossier, c'est à toi de les retirer.

## Ce qui passe par Internet

Régie marche sans connexion. Elle s'en sert dans quatre cas, et tu peux tous les refuser :

- une fois par heure au plus, ou quand tu cliques sur « Chercher maintenant », elle demande à GitHub le numéro de la dernière version. Elle ne la télécharge que si tu cliques dessus ou si ton IA le demande ;
- si tu le demandes, elle télécharge le modèle d'écoute depuis Hugging Face ;
- si tu connectes ton Fewchat, elle y lit tes automations à l'adresse que tu donnes. Ta connexion reste dans le trousseau de l'ordinateur. Si tu passes par Instagram, une fenêtre de Régie ouvre ton Fewchat puis la page d'Instagram, et n'en garde que la connexion à Fewchat ;
- si tu connectes ton Metricool, elle le lit à l'ouverture, puis toutes les heures. Tu acceptes dans ton navigateur, sur la page de Metricool : Régie ne voit pas ton mot de passe, et n'a que le droit de lire.

Aucune statistique ne part.

## Un problème, une idée

Ouvre une [demande sur GitHub](https://github.com/Kevin-hDev/regie/issues). Joins le journal si quelque chose a échoué : dans Réglages, « Historique et version », clique sur « Montrer le journal ». Il ne contient ni nom de fichier, ni texte à toi. Pour une faille de sécurité, n'ouvre pas de demande, tout le monde la lirait : passe par le bouton « Report a vulnerability » de l'onglet [Security](https://github.com/Kevin-hDev/regie/security).

## Le construire soi-même

Il faut Rust, Node.js 22 ou plus récent, `tauri-cli` 2 et trois programmes livrés avec l'appli : `ffmpeg`, `ffprobe` et `whisper-cli`. La recette `outils/programmes/fabriquer.sh` les fabrique ; son début dit ce qu'elle demande sur Mac et pour Windows.

Sur Mac, avec un dossier de travail neuf pour la recette :

```bash
npm ci
outils/programmes/fabriquer.sh ~/regie-programmes
outils/livrer-mac.sh
```

L'installateur arrive dans `target/release/bundle/dmg`. Pour Windows, suis [le fichier de GitHub](.github/workflows/windows.yml), qui montre la fabrication complète.

L'organisation du code et ses raisons sont dans [docs/architecture.md](docs/architecture.md). Ce qui change d'une version à l'autre est dans [CHANGELOG.md](CHANGELOG.md), en anglais.

## Licence

Le code de Régie est sous [licence MIT](LICENSE). Elle est livrée avec FFmpeg et x264 (GPL), LAME et dav1d, qui lisent et fabriquent les vidéos, et avec whisper.cpp (MIT), qui écoute les paroles. Leurs sources exactes sont jointes à chaque version, et tous les textes de licence se lisent dans l'application, à « À propos ».

TikTok, Instagram, YouTube, Facebook, X, LinkedIn, Claude, Metricool et Fewchat appartiennent à leurs propriétaires. Régie n'est ni affiliée à eux, ni approuvée par eux : elle montre leur nom et leur logo pour dire de quel service elle parle.
