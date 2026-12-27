#!/bin/bash
# Range dans target/publication les fichiers d'une nouvelle version : installateurs, archive de mise à jour du Mac, signatures. N'envoie rien.
# Usage : outils/preparer-version.sh <clé privée> [installateur Windows]     (après outils/livrer-mac.sh)
# La marche complète est dans docs/publier-une-version.md.
set -euo pipefail
cle=${1:?"Donne le chemin de la clé privée."}
windows=${2:-}
[[ $cle = /* ]] || cle=$PWD/$cle
[[ -z $windows || $windows = /* ]] || windows=$PWD/$windows
cd "$(dirname "$0")/.."

refuser() {
	echo "$1" >&2
	exit 1
}

numero=$(node -p 'require("./package.json").version')
[[ $numero =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || refuser "Le numéro « $numero » n'est pas de la forme 1.2.3."
grep -qx "version = \"$numero\"" Cargo.toml || refuser "Cargo.toml et package.json n'ont pas le même numéro."

appli=target/release/bundle/macos/Régie.app
[[ $(plutil -extract CFBundleShortVersionString raw -o - "$appli/Contents/Info.plist") = "$numero" ]] || refuser "L'appli fabriquée n'est pas la $numero : relance outils/livrer-mac.sh."
codesign --verify --deep --strict "$appli"
publique=$(tr -d '[:space:]' < crates/appli/cle-publique.txt)
[[ -n $publique ]] || refuser "crates/appli/cle-publique.txt est vide : cette appli ne saurait pas installer les versions suivantes."
grep -qaF "$publique" "$appli/Contents/MacOS/regie" || refuser "L'appli a été fabriquée avant la clé publique : relance outils/livrer-mac.sh."

# Ces noms sont ceux que l'appli demande : crates/appli/src/remplacer.rs et remplacer_windows.rs, qu'un essai compare à ce fichier.
pour_mac="Regie_${numero}_macos_aarch64.tar.gz"
pour_windows="Regie_${numero}_windows_x64-setup.exe"
ici=$PWD/target/publication/$numero
[[ ! -e $ici ]] || refuser "$ici existe déjà : mets-le de côté d'abord."
mkdir -p "$ici"
# Un mot de passe mal tapé, et le dossier à moitié fait bloquerait l'essai suivant.
fini=
trap '[[ -n $fini ]] || rm -r "$ici"' EXIT
cp "target/release/bundle/dmg/Régie_${numero}_aarch64.dmg" "$ici/Regie_${numero}_macos_aarch64.dmg"
# Sans le nom de la personne qui fabrique, ni les fichiers « ._ » de macOS.
COPYFILE_DISABLE=1 tar --uid 0 --gid 0 --uname '' --gname '' -czf "$ici/$pour_mac" -C "$(dirname "$appli")" "$(basename "$appli")"
a_signer=("$ici/$pour_mac")
if [[ -n $windows ]]; then
	cp "$windows" "$ici/$pour_windows"
	a_signer+=("$ici/$pour_windows")
fi

if [[ -z ${TAURI_SIGNING_PRIVATE_KEY_PASSWORD+dit} ]]; then
	read -rsp "Mot de passe de la clé : " TAURI_SIGNING_PRIVATE_KEY_PASSWORD
	echo
	export TAURI_SIGNING_PRIVATE_KEY_PASSWORD
fi
for fichier in "${a_signer[@]}"; do
	cargo tauri signer sign --private-key-path "$cle" "$fichier" > /dev/null
done
unset TAURI_SIGNING_PRIVATE_KEY_PASSWORD

# Le même code que chez l'utilisateur dit s'il acceptera ces fichiers.
dit=$(REGIE_VERSION_PREPAREE=$(printf '%s\n' "${a_signer[@]}") cargo test --locked -p regie-commandes --lib -- --ignored --exact mise_a_jour::signature::essais::la_version_preparee_sera_acceptee 2>&1) || refuser "$dit"
[[ $dit = *"1 passed"* ]] || refuser "Le contrôle des signatures n'a pas tourné."
fini=oui
[[ -n $windows ]] || echo "Sans installateur Windows : sous Windows, Régie renverra une erreur au lieu de se mettre à jour."
ls -lh "$ici"
