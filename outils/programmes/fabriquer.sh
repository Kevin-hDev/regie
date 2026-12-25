#!/bin/bash
# Fabrique ffmpeg, ffprobe et whisper-cli, livrés avec Régie, depuis les sources figées de sources.txt.
# Usage : outils/programmes/fabriquer.sh <dossier de travail>     (chemin sans espace ; repris là où il s'est arrêté)
# Sur un Mac à puce Apple : les trois, pour Mac. Demande clang, cmake, ninja, pkg-config, python3, git.
# Pour Windows, en deux fois : FFmpeg sous Linux (en plus : mingw-w64, nasm, make), whisper sous Windows (Visual Studio, Git Bash).
# Pourquoi deux fois : fabriqué par mingw, ce que whisper calcule vite plante sous Windows (GCC, défaut 54412).
# COEURS=4 pour ménager l'ordinateur.
set -euo pipefail
ici=$(cd "$(dirname "$0")" && pwd)
depot=$(cd "$ici/../.." && pwd)

case "$(uname -sm)" in
	"Darwin arm64") machine=mac cible=aarch64-apple-darwin fin='' tout=$(sysctl -n hw.ncpu) ;;
	"Linux x86_64") machine=linux cible=x86_64-pc-windows-msvc fin=.exe tout=$(nproc) ;;
	MINGW64_NT*x86_64) machine=windows cible=x86_64-pc-windows-msvc fin=.exe tout=$(nproc) ;;
	*)
		echo "Cette recette ne connaît pas cet ordinateur : $(uname -sm)." >&2
		exit 1
		;;
esac
coeurs=${COEURS:-$tout}
croise=x86_64-w64-mingw32
sources=()
if [ "$machine" = windows ]; then sources=(whisper.cpp); fi
"$ici/prendre.sh" "$1" ${sources[@]+"${sources[@]}"}
travail=$(cd "$1" && pwd)
racine="$travail/racine"
mkdir -p "$racine/lib/pkgconfig"

# La même que `minimumSystemVersion` de tauri.livraison.conf.json.
if [ "$machine" = mac ]; then export MACOSX_DEPLOYMENT_TARGET=14.0; fi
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

# Ce que chaque source demande pour être fabriquée ici.
pour_x264=() pour_dav1d=() pour_lame=(--build="$cible") pour_ffmpeg=(--cc=clang)
if [ "$machine" = linux ]; then
	pour_x264=(--host="$croise" --cross-prefix="$croise-")
	pour_dav1d=(--cross-file "package/crossfiles/$croise.meson")
	pour_lame=(--host="$croise")
	# Un compilateur croisé ne lit pas LIBRARY_PATH ; ce chemin court ne dit rien de cette machine.
	pour_ffmpeg=(--arch=x86_64 --target-os=mingw32 --cross-prefix="$croise-" --pkg-config=pkg-config --extra-ldflags='-static -L../racine/lib')
fi

fabriquer_x264() {
	./configure --prefix="$racine" ${pour_x264[@]+"${pour_x264[@]}"} --enable-static --enable-pic --disable-cli --disable-opencl &&
		make -j "$coeurs" && make install
}

fabriquer_lame() {
	./configure --prefix="$racine" "${pour_lame[@]}" --disable-shared --enable-static --disable-frontend --disable-decoder --disable-dependency-tracking &&
		make -j "$coeurs" && make install
}

meson() { PYTHONPATH="$travail/meson" python3 -m mesonbuild.mesonmain "$@"; }

fabriquer_dav1d() {
	meson setup fabrique ${pour_dav1d[@]+"${pour_dav1d[@]}"} --prefix "$racine" --libdir lib --buildtype release --default-library static -Denable_tools=false -Denable_tests=false &&
		meson compile -C fabrique -j "$coeurs" && meson install -C fabrique
}

# lavfi : l'entrée des sons et des images fabriqués, que FFmpeg range parmi les appareils.
fabriquer_ffmpeg() {
	{ ./configure "${pour_ffmpeg[@]}" --enable-gpl --enable-libx264 --enable-libmp3lame --enable-libdav1d --enable-zlib \
		--pkg-config-flags=--static --disable-autodetect --disable-network --disable-ffplay --disable-doc --disable-debug \
		--disable-indevs --disable-outdevs --enable-indev=lavfi || { tail -n 20 ffbuild/config.log && false; }; } &&
		make -j "$coeurs" "ffmpeg$fin" "ffprobe$fin"
}

# Sous Windows : sans les bibliothèques de Visual Studio, que tous les ordinateurs n'ont pas.
fabriquer_whisper() {
	local sans_dossier="-ffile-prefix-map=$travail=." reglages=()
	if [ "$machine" = windows ]; then
		reglages=(-A x64 -DCMAKE_POLICY_DEFAULT_CMP0091=NEW -DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded)
	else
		reglages=(-G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_FLAGS="$sans_dossier" -DCMAKE_CXX_FLAGS="$sans_dossier" -DCMAKE_OBJC_FLAGS="$sans_dossier")
	fi
	cmake -S . -B fabrique "${reglages[@]}" -DBUILD_SHARED_LIBS=OFF \
		-DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_SERVER=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF -DGGML_CCACHE=OFF &&
		cmake --build fabrique --config Release --target whisper-cli -j "$coeurs"
}

# Cherché avant de fabriquer : sans lui, `etrangeres` ne verrait rien et tout passerait pour bon.
if [ "$machine" != mac ] && ! lecteur=$(command -v objdump || command -v llvm-objdump); then
	echo "Il manque objdump, ou llvm-objdump, pour contrôler les programmes." >&2
	exit 1
fi

# Les bibliothèques demandées par un programme qui ne sont pas celles du système.
etrangeres() {
	if [ "$machine" = mac ]; then
		otool -L "$1" | tail -n +2 | grep -vE '^[[:space:]]+(/usr/lib/|/System/Library/)'
	else
		"$lecteur" -p "$1" | awk '/DLL Name:/ { print $3 }' |
			grep -viE '^(advapi32|bcrypt|gdi32|kernel32|msvcrt|ole32|oleaut32|psapi|secur32|shell32|shlwapi|user32|ws2_32|api-ms-win-[a-z0-9-]+)\.dll$'
	fi
}

poser() { # fichier nom
	local pose="$depot/crates/appli/programmes/$2-$cible$fin"
	mkdir -p "${pose%/*}"
	case "$machine" in
		mac) strip -x -o "$pose" "$1" ;;
		linux) "$croise-strip" -o "$pose" "$1" ;;
		windows) cp "$1" "$pose" ;;
	esac
	if etrangeres "$pose"; then
		echo "$2 dépend d'une bibliothèque de cette machine." >&2
		exit 1
	fi
	if grep -aoF -e "$HOME" -e "$travail" "$pose" | sort -u | grep .; then
		echo "$2 porte un dossier de cette machine." >&2
		exit 1
	fi
	echo "Posé : $2, $(($(wc -c < "$pose") / 1000000)) Mo"
}

version() { awk -v nom="$1" '$1 == nom { print $2 }' "$ici/sources.txt"; }

licence() { # titre fichier…
	local titre="$1"
	shift
	mkdir -p "$ici/licences"
	(cd "$travail" && cat "$@") > "$ici/licences/$titre.txt"
}

if [ "$machine" != windows ]; then
	etape x264 fabriquer_x264
	etape lame fabriquer_lame
	etape dav1d fabriquer_dav1d
	etape ffmpeg fabriquer_ffmpeg
	poser "$travail/ffmpeg/ffmpeg$fin" ffmpeg
	poser "$travail/ffmpeg/ffprobe$fin" ffprobe
	licence "FFmpeg $(version ffmpeg)" ffmpeg/LICENSE.md ffmpeg/COPYING.GPLv2
	licence "x264 $(version x264)" x264/COPYING
	licence "LAME $(version lame)" lame/COPYING
	licence "dav1d $(version dav1d)" dav1d/COPYING
	if [ "$machine" = linux ]; then licence "mingw-w64" /usr/share/doc/mingw-w64-common/copyright; fi
fi
if [ "$machine" != linux ]; then
	etape whisper.cpp fabriquer_whisper
	dossier="$travail/whisper.cpp/fabrique/bin"
	if [ "$machine" = windows ]; then dossier="$dossier/Release"; fi
	poser "$dossier/whisper-cli$fin" whisper-cli
	licence "whisper.cpp $(version whisper.cpp)" whisper.cpp/LICENSE
fi
