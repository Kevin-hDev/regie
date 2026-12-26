#!/bin/bash
# Prend chaque source de sources.txt, vérifie son empreinte, puis l'ouvre dans <dossier de travail>/<nom>.
# Usage : outils/programmes/prendre.sh <dossier de travail> [nom…]     (sans nom : toutes)
set -euo pipefail
ici=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1/archives"
travail=$(cd "$1" && pwd)
shift
voulues=" $* "

# Une source déjà ouverte n'est pas rouverte, ni refabriquée : avec d'autres versions, c'est l'ancienne qui serait livrée.
for f in sources.txt fabriquer.sh; do
	if [ -f "$travail/$f" ] && ! cmp -s "$ici/$f" "$travail/$f"; then
		echo "$f a changé depuis que ce dossier de travail a servi : donne-en un neuf." >&2
		exit 1
	fi
	cp "$ici/$f" "$travail/$f"
done

ouvrir() { # archive dossier
	mkdir -p "$2"
	case "$1" in
		*.whl) python3 -I -m zipfile -e "$1" "$2" ;;
		*) tar -xf "$1" -C "$2" --strip-components 1 ;;
	esac
}

# Git Bash n'a pas shasum, et les Mac d'avant macOS 15 n'ont pas sha256sum.
empreinte_de() { if command -v sha256sum > /dev/null; then sha256sum < "$1"; else shasum -a 256 < "$1"; fi | cut -d ' ' -f 1; }

prendre_archive() { # nom version adresse empreinte
	local archive="$travail/archives/$1-$2-${3##*/}"
	if [ ! -f "$archive" ]; then
		curl --disable --proto =https --proto-redir =https --location --fail --silent --show-error --max-filesize 60000000 --output "$archive.partiel" "$3"
		mv "$archive.partiel" "$archive"
	fi
	if [ "$(empreinte_de "$archive")" != "$4" ]; then
		echo "Empreinte inattendue pour $1 : ce n'est pas la source prévue, rien n'est fabriqué." >&2
		exit 1
	fi
	if [ ! -d "$travail/$1" ]; then
		ouvrir "$archive" "$travail/$1.partiel"
		mv "$travail/$1.partiel" "$travail/$1"
	fi
}

# Demandé par son numéro de commit, un dépôt ne peut pas rendre autre chose : Git le vérifie.
prendre_depot() { # nom adresse commit
	[ -d "$travail/$1/.git" ] || git init --quiet "$travail/$1"
	[ "$(git -C "$travail/$1" rev-parse --quiet --verify HEAD || true)" != "$3" ] || return 0
	git -C "$travail/$1" fetch --quiet --depth 1 "$2" "$3"
	git -C "$travail/$1" -c advice.detachedHead=false checkout --quiet FETCH_HEAD
}

while read -r nom version adresse empreinte; do
	case "$nom" in '' | '#'*) continue ;; esac
	case "$voulues" in '  ' | *" $nom "*) ;; *) continue ;; esac
	echo "Source : $nom $version"
	case "$adresse" in
		*.git) prendre_depot "$nom" "$adresse" "$empreinte" ;;
		*) prendre_archive "$nom" "$version" "$adresse" "$empreinte" ;;
	esac
done < "$ici/sources.txt"
