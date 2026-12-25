// Ce qui n'est pas encore sur le disque, gardé sur l'appareil, une entrée par texte. Ce module en est le seul écrivain.
import type { Garde } from './enregistreur.ts';

const PREFIXE = 'regie-script ';
const VERSION = 1;
const GARDES_MAX = 20;
const cle = (video: string, chemin: string) => `${PREFIXE}${video} ${chemin}`;
const texte = (valeur: unknown): valeur is string | null => valeur === null || typeof valeur === 'string';

export function lireGarde(video: string, chemin: string): Garde | null {
	try {
		const lu = JSON.parse(localStorage.getItem(cle(video, chemin)) ?? 'null') as (Partial<Garde> & { version?: unknown }) | null;
		if (lu?.version !== VERSION || typeof lu.empreinte !== 'string' || !texte(lu.contenu) || !texte(lu.cote)) return null;
		return { contenu: lu.contenu, empreinte: lu.empreinte, cote: lu.cote };
	} catch (erreur) {
		console.warn('Texte gardé illisible', erreur);
		return null;
	}
}

export function noterGarde(video: string, chemin: string, garde: Garde | null): void {
	try {
		if (garde === null) return localStorage.removeItem(cle(video, chemin));
		const autres = Object.keys(localStorage).filter((nom) => nom.startsWith(PREFIXE) && nom !== cle(video, chemin));
		for (const nom of autres.slice(0, Math.max(0, autres.length - GARDES_MAX + 1))) localStorage.removeItem(nom);
		localStorage.setItem(cle(video, chemin), JSON.stringify({ version: VERSION, ...garde }));
	} catch (erreur) {
		// Mémoire pleine ou fermée : le texte reste à l'écran, et part au disque une seconde après.
		console.warn('Texte non gardé sur l’appareil', erreur);
	}
}
