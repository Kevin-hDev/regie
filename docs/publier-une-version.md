# Publier une version

Régie regarde sur GitHub la dernière version publiée. Dès qu'une version sort, son bouton apparaît chez ceux qui ont Régie ouverte, dans l'heure.

## Une seule fois : la clé

Chaque version est signée avec une clé privée. Régie n'installe rien d'autre que ce que cette clé a signé.

```bash
cargo tauri signer generate -w ~/.tauri/regie.key
```

La commande demande un mot de passe et écrit deux fichiers dans `~/.tauri` : `regie.key`, à ne donner à personne, et `regie.key.pub`, la moitié publique.

- **Garde `regie.key` et son mot de passe à deux endroits sûrs, hors du dépôt.** Perdus, plus aucune mise à jour ne s'installe : chacun devra retélécharger Régie à la main. Volés, ils permettent d'installer n'importe quoi chez ceux qui ont Régie.
- La moitié publique va dans le dépôt, puis dans l'appli à la fabrication suivante :

```bash
cp ~/.tauri/regie.key.pub crates/appli/cle-publique.txt
```

Une appli fabriquée avant ne sait pas se mettre à jour : son bouton ouvre la page de la version.

## À chaque version

1. **Le numéro**, de la forme `1.2.3`, plus grand que le précédent. Écris-le dans `Cargo.toml`, puis laisse ces deux commandes le reporter dans `package.json` et dans les deux fichiers de verrou :

```bash
npm version 1.0.0 --no-git-tag-version && cargo update --workspace --offline
```

   Dans `CHANGELOG.md`, donne ce numéro et la date du jour à la partie « Unreleased », et laisse une partie « Unreleased » vide au-dessus.

2. **Les contrôles**, tous verts : voir « Vérifier » dans [architecture.md](architecture.md).
3. **L'installateur Mac** : `outils/livrer-mac.sh`.
4. **L'installateur Windows** : pousse le même commit sur la branche `windows-essai`, puis prends `installateur-windows` sur la page du passage.
5. **Les fichiers à envoyer**, signés, puis relus par le même code que chez l'utilisateur :

```bash
outils/preparer-version.sh ~/.tauri/regie.key ~/Downloads/installateur-windows/Régie_1.0.0_x64-setup.exe
```

6. **Les sources des programmes livrés**, que leurs licences demandent de joindre : `outils/programmes/joindre-sources.sh <dossier de travail> target/publication/1.0.0/sources-des-programmes.tar`.
7. **Un brouillon sur GitHub**, que personne d'autre ne voit :

```bash
gh release create v1.0.0 --draft --title "Régie 1.0.0" --notes-file notes.md target/publication/1.0.0/*
```

L'étiquette est `v` suivi du numéro, sans rien d'autre : Régie ignore toute autre forme. Les noms des fichiers ne se changent pas, l'appli les demande tels quels.

8. **Publie le brouillon** depuis sa page. À partir de là, tout le monde le reçoit.
9. **Ouvre la version d'avant** et clique sur le bouton : elle se ferme, puis la nouvelle s'ouvre.

Une version ratée ne se remplace pas sous le même numéro : retire-la, et publie la suivante. *Ceux qui l'ont déjà installée ne la redemanderaient pas.*
