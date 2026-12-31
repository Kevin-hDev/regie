// Le nom que Régie donnera au fichier, montré avant l'export. Les mêmes règles que `nettoyer`, dans
// `crates/commandes/src/noms.rs` : le moteur a le dernier mot, et leurs essais ont les mêmes cas.

import type { FormatExport } from '../../../plateforme/contrat/FormatExport.ts';

const TIGE_OCTETS = 180;
const EXTENSION_OCTETS = 20;
/** Ils font lire un nom dans l'autre sens. */
const RETOURNENT = /[\u200e\u200f\u202a-\u202e\u2066-\u2069]/g;
const REFUSES = /[\p{Cc}\u2028\u2029%/\\<>:"|?*]/gu;
const BORDS = /^[.\p{White_Space}]+|[.\p{White_Space}]+$/gu;
/** Windows y voit un appareil. */
const RESERVE = /^(con|prn|aux|nul|conin\$|conout\$|(com|lpt)[0-9¹²³])\s*(\.|$)/i;

const octets = (texte: string): number => new TextEncoder().encode(texte).length;

function raccourcir(texte: string, max: number): string {
	let [garde, reste] = ['', max];
	for (const signe of texte) {
		reste -= octets(signe);
		if (reste < 0) break;
		garde += signe;
	}
	return garde;
}

export function nettoyer(nom: string): string {
	const propre = nom.normalize('NFC').replace(RETOURNENT, '').replace(REFUSES, '_').replace(BORDS, '');
	const point = propre.lastIndexOf('.');
	const extension = point === -1 || octets(propre.slice(point + 1)) > EXTENSION_OCTETS ? '' : propre.slice(point);
	const tige = raccourcir(propre.slice(0, propre.length - extension.length), TIGE_OCTETS).replace(BORDS, '');
	const entier = `${tige}${extension}` || 'fichier';
	return RESERVE.test(entier) ? `_${entier}` : entier;
}

export const nomDuFichier = (nom: string, format: FormatExport = 'video'): string => `${nettoyer(nom)}-${format === 'video' ? 'finale.mp4' : `son.${format}`}`;
