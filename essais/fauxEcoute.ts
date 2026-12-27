// Un faux whisper et un faux curl qui font ce que les vrais font, et un modèle minuscule : les mêmes que ceux des essais du moteur
// (`crates/commandes/src/essais/paroles/mod.rs`). Rien ne touche au réseau.
import { createHash } from 'node:crypto';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import type { VraiBanc } from './vraiBanc.ts';

const WHISPER = `echo "$@" >> '{faux}/ecoutes'
echo $$ > '{faux}/numero'
echo 'whisper_print_progress_callback: progress =  15%' >&2
while [ -e '{faux}/bloque' ]; do sleep 0.02; done
[ -e '{faux}/echoue' ] && exit 11
cp ecoute.wav '{faux}/entendu.wav'
cp '{faux}/resultat.json' ecoute.json`;

const CURL = `# Régie lui demande aussi sa dernière version : là, rien à écrire.
case "$*" in *--output*) ;; *) exit 22 ;; esac
echo "$@" >> '{faux}/appels'
echo $$ > '{faux}/numero'
sortie='ggml-large-v3-turbo.bin.partiel'
deja() { if [ -e "$sortie" ]; then wc -c < "$sortie" | tr -d ' '; else echo 0; fi; }
suite() { tail -c +$(($(deja) + 1)) '{faux}/serveur'; }
[ $(deja) -ge $(wc -c < '{faux}/serveur') ] && exit 22
if [ -e '{faux}/coupe' ] || [ -e '{faux}/bloque' ]; then suite | head -c 100 > '{faux}/bout'; cat '{faux}/bout' >> "$sortie"; fi
[ -e '{faux}/coupe' ] && exit 18
while [ -e '{faux}/bloque' ]; do sleep 0.02; done
suite > '{faux}/bout'
cat '{faux}/bout' >> "$sortie"`;

const MODELE = Buffer.from(Array.from({ length: 5_000 }, (_, i) => (i * i) % 251));

/** « Bonjour à tous. » de 0,1 à 0,9 s, « On plante des radis. » de 1,0 à 1,9 s, comme whisper les écrit. */
function deuxPhrases(): string {
	const bornes = (from: number, to: number) => ({ from, to });
	const segment = (from: number, to: number, jetons: [string, number, number][]) => ({
		offsets: bornes(from, to),
		text: jetons.filter(([texte]) => !texte.startsWith('[_')).map(([texte]) => texte).join(''),
		tokens: jetons.map(([text, de, a]) => ({ offsets: bornes(de, a), text })),
	});
	return JSON.stringify({ systeminfo: 'x', result: { language: 'fr' }, transcription: [
		segment(100, 900, [['[_BEG_]', 0, 0], [' Bonjour', 100, 500], [' à', 500, 600], [' tous', 600, 900], ['.', 900, 900]]),
		segment(1000, 1900, [[' On', 1000, 1200], [' plante', 1200, 1500], [' des', 1500, 1600], [' rad', 1600, 1700], ['is', 1700, 1900], ['.', 1900, 1900]]),
	] });
}

/** `bloquer` les arrête en route, `echouer` fait rater whisper, `couper` fait perdre la connexion à curl après cent octets. */
export type Ecoute = Record<'bloquer' | 'debloquer' | 'echouer' | 'reussir' | 'couper' | 'reprendre', () => void>;

/** À poser avant de lancer le banc. `modele` : déjà installé. */
export function poserEcoute(reel: VraiBanc, { modele = true } = {}): Ecoute {
	const faux = reel.chemin('ecoute');
	mkdirSync(faux, { recursive: true });
	const ecrire = (nom: string, contenu: string | Buffer, mode?: number) => writeFileSync(`${faux}/${nom}`, contenu, { mode });
	for (const [nom, lignes] of [['whisper-cli', WHISPER], ['curl', CURL]] as const) ecrire(nom, `#!/bin/sh\n${lignes.replaceAll('{faux}', faux)}\n`, 0o755);
	ecrire('resultat.json', deuxPhrases());
	ecrire('serveur', MODELE);
	ecrire('attendu', `${MODELE.length}\n${createHash('sha256').update(MODELE).digest('hex')}\n`);
	if (modele) {
		mkdirSync(reel.chemin('donnees/modeles'), { recursive: true });
		writeFileSync(reel.chemin('donnees/modeles/ggml-large-v3-turbo.bin'), MODELE);
	}
	const mettre = (conduite: string) => () => ecrire(conduite, '');
	const retirer = (conduite: string) => () => rmSync(`${faux}/${conduite}`);
	return { bloquer: mettre('bloque'), debloquer: retirer('bloque'), echouer: mettre('echoue'), reussir: retirer('echoue'), couper: mettre('coupe'), reprendre: retirer('coupe') };
}
