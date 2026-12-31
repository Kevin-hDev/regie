#!/bin/bash
# Fabrique l'installateur Mac dans target/release/bundle/dmg.
# Usage : outils/livrer-mac.sh     (après outils/programmes/fabriquer.sh ; demande tauri-cli)
# CI=true : sans ranger la fenêtre de l'image disque, donc sans que le Finder s'ouvre.
set -euo pipefail
cd "$(dirname "$0")/.."

# Rust recopie dans le programme le chemin de chaque source, donc le nom de la personne qui le fabrique.
export RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$(rustc --print sysroot)=rust --remap-path-prefix=$PWD=regie"
cargo tauri build --config crates/appli/tauri.livraison.conf.json --bundles app,dmg -- --locked

appli=target/release/bundle/macos/Régie.app
if grep -rlaF -e "$HOME" -e "$PWD" "$appli"; then
	echo "L'appli porte un dossier de cette machine : à ne pas distribuer." >&2
	exit 1
fi
codesign --verify --deep --strict "$appli"
# Sans la phrase, macOS ferme l'appli dès que le micro s'ouvre ; sans le droit, le micro reste muet et rien ne le dit.
if ! plutil -extract NSMicrophoneUsageDescription raw "$appli/Contents/Info.plist" >/dev/null || ! codesign -d --entitlements - --xml "$appli" 2>/dev/null | grep com.apple.security.device.audio-input >/dev/null; then
	echo "L'appli ne peut pas se servir du micro : à ne pas distribuer." >&2
	exit 1
fi
du -h target/release/bundle/dmg/*.dmg
