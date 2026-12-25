// Le retour en cours de saisie, gardé sur l'appareil : fermer, changer d'écran ou un refus ne le perd pas.
import { lirePreference, noterPreference } from '../../../donnees/preferences.ts';

/** id : le retour qu'on corrige, ou null pour un nouveau. */
export type Brouillon = { id: string | null; instantS: number; texte: string; point: { x: number; y: number } | null };

const cle = (video: string) => `retour ${video}`;
const part = (valeur: unknown): valeur is number => typeof valeur === 'number' && valeur >= 0 && valeur <= 1;

export function lireBrouillon(video: string): Brouillon | null {
	const lu = lirePreference(cle(video));
	if (typeof lu !== 'string') return null;
	try {
		const { id, instantS, texte, point } = JSON.parse(lu) as Partial<Brouillon>;
		if (typeof texte !== 'string' || typeof instantS !== 'number' || !Number.isFinite(instantS) || (id !== null && typeof id !== 'string')) return null;
		return { id, instantS, texte, point: point && part(point.x) && part(point.y) ? { x: point.x, y: point.y } : null };
	} catch (erreur) {
		console.warn('Brouillon illisible', erreur);
		return null;
	}
}

export const noterBrouillon = (video: string, brouillon: Brouillon | null): void => noterPreference(cle(video), brouillon && JSON.stringify(brouillon));
