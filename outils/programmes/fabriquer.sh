#!/bin/bash
# Fabrique ffmpeg, ffprobe et whisper-cli, livrés avec Régie, depuis les sources figées de sources.txt.
# Usage : outils/programmes/fabriquer.sh <dossier de travail>     (chemin sans espace ; repris là où il s'est arrêté)
# Demande : clang, cmake, ninja, pkg-config, python3, git. COEURS=4 pour ménager l'ordinateur.
set -euo pipefail
ici=$(cd "$(dirname "$0")" && pwd)
depot=$(cd "$ici/../.." && pwd)

if [ "$(uname -sm)" != "Darwin arm64" ]; then
	echo "Cette recette ne connaît que les Mac à puce Apple." >&2
	exit 1
fi
"$ici/prendre.sh" "$1"
travail=$(cd "$1" && pwd)
cible=aarch64-apple-darwin
coeurs=${COEURS:-$(sysctl -n hw.ncpu)}
racine="$travail/racine"
mkdir -p "$racine/lib/pkgconfig"

# La même que `minimumSystemVersion` de tauri.livraison.conf.json.
export MACOSX_DEPLOYMENT_TARGET=14.0
# Seules les bibliothèques fabriquées ici se trouvent : une de Homebrew marcherait sur cette machine et nulle part ailleurs.
export PKG_CONFIG_LIBDIR="$racine/lib/pkgconfig"
# Par l'environnement plutôt qu'en réglage : FFmpeg recopie ses réglages dans le programme, et le dossier de travail avec.
export CPATH="$racine/include" LIBRARY_PATH="$racine/lib"

# Une étape finie laisse une marque : relancée, la recette passe à la suivante.
# Les commandes d'une étape s'enchaînent par && : appelée dans une condition, elle n'est plus arrêtée par `set -e`.
etape() { # nom fonction
	if [ -f "$travail/$1.fait" ]; then return; fi
	echo "Fabrication : $1"
	if ! (cd "$travail/$1" && "$2") > "$travail/$1.sortie.txt" 2>&1; then
		tail -30 "$travail/$1.sortie.txt" >&2
		exit 1
	fi
	touch "$travail/$1.fait"
}

fabriquer_x264() {
	./configure --prefix="$racine" --enable-static --enable-pic --disable-cli --disable-opencl &&
		make -j "$coeurs" && make install
}

fabriquer_lame() {
	./configure --prefix="$racine" --build="$cible" --disable-shared --enable-static --disable-frontend --disable-decoder --disable-dependency-tracking &&
		make -j "$coeurs" && make install
}

meson() { PYTHONPATH="$travail/meson" python3 -m mesonbuild.mesonmain "$@"; }

fabriquer_dav1d() {
	meson setup fabrique --prefix "$racine" --libdir lib --buildtype release --default-library static -Denable_tools=false -Denable_tests=false &&
		meson compile -C fabrique -j "$coeurs" && meson install -C fabrique
}

# lavfi : l'entrée des sons et des images fabriqués, que FFmpeg range parmi les appareils.
fabriquer_ffmpeg() {
	./configure --cc=clang --enable-gpl --enable-libx264 --enable-libmp3lame --enable-libdav1d --enable-zlib \
		--pkg-config-flags=--static --disable-autodetect --disable-network --disable-ffplay --disable-doc --disable-debug \
		--disable-indevs --disable-outdevs --enable-indev=lavfi &&
		make -j "$coeurs" ffmpeg ffprobe
}

fabriquer_whisper() {
	local sans_dossier="-ffile-prefix-map=$travail=."
	cmake -S . -B fabrique -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF \
		-DCMAKE_C_FLAGS="$sans_dossier" -DCMAKE_CXX_FLAGS="$sans_dossier" -DCMAKE_OBJC_FLAGS="$sans_dossier" \
		-DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_SERVER=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF -DGGML_CCACHE=OFF &&
		cmake --build fabrique --target whisper-cli -j "$coeurs"
}

poser() { # fichier nom
	local pose="$depot/crates/appli/programmes/$2-$cible"
	mkdir -p "${pose%/*}"
	strip -x -o "$pose" "$1"
	if otool -L "$pose" | tail -n +2 | grep -vE '^[[:space:]]+(/usr/lib/|/System/Library/)'; then
		echo "$2 dépend d'une bibliothèque de cette machine." >&2
		exit 1
	fi
	if strings -a "$pose" | grep -F -e "$HOME" -e "$travail"; then
		echo "$2 porte un dossier de cette machine." >&2
		exit 1
	fi
	echo "Posé : $2, $(($(stat -f %z "$pose") / 1000000)) Mo"
}

version() { awk -v nom="$1" '$1 == nom { print $2 }' "$ici/sources.txt"; }

licence() { # titre fichier…
	local titre="$1"
	shift
	mkdir -p "$ici/licences"
	(cd "$travail" && cat "$@") > "$ici/licences/$titre.txt"
}

etape x264 fabriquer_x264
etape lame fabriquer_lame
etape dav1d fabriquer_dav1d
etape ffmpeg fabriquer_ffmpeg
etape whisper.cpp fabriquer_whisper
poser "$travail/ffmpeg/ffmpeg" ffmpeg
poser "$travail/ffmpeg/ffprobe" ffprobe
poser "$travail/whisper.cpp/fabrique/bin/whisper-cli" whisper-cli
licence "FFmpeg $(version ffmpeg)" ffmpeg/LICENSE.md ffmpeg/COPYING.GPLv2
licence "x264 $(version x264)" x264/COPYING
licence "LAME $(version lame)" lame/COPYING
licence "dav1d $(version dav1d)" dav1d/COPYING
licence "whisper.cpp $(version whisper.cpp)" whisper.cpp/LICENSE
