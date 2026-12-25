#!/bin/bash
# Réunit en une archive les sources exactes des programmes livrés, à joindre à chaque version sur GitHub :
# la GPL de FFmpeg et de x264 le demande à qui donne les programmes.
# Usage : outils/programmes/joindre-sources.sh <dossier de travail> <archive.tar>
set -euo pipefail
ici=$(cd "$(dirname "$0")" && pwd)
"$ici/prendre.sh" "$1"
travail=$(cd "$1" && pwd)
reunies=$(mktemp -d)
trap 'rm -r "$reunies"' EXIT
while read -r nom version adresse empreinte; do
	case "$nom" in '' | '#'*) continue ;; esac
	case "$adresse" in
		*.git) git -C "$travail/$nom" archive --format=tar.gz --prefix="$nom-$version/" --output="$reunies/$nom-$version.tar.gz" "$empreinte" ;;
		*) cp "$travail/archives/$nom-$version-${adresse##*/}" "$reunies/" ;;
	esac
done < "$ici/sources.txt"
cp "$ici/sources.txt" "$ici/prendre.sh" "$ici/fabriquer.sh" "$reunies/"
tar -cf "$2" -C "$reunies" .
echo "Sources réunies : $(($(wc -c < "$2") / 1000000)) Mo"
