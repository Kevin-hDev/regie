// La correction commencée, gardée sur l'appareil : changer de volet, d'écran, ou un refus ne la perd pas.
import { lirePreference, noterPreference } from '../../../donnees/preferences.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';

/** avant : ce que la phrase disait quand la correction a commencé. */
export type Brouillon = { phrase: Id; avant: string; texte: string };

const cle = (video: Id) => `paroles ${video}`;

export function lireBrouillon(video: Id): Brouillon | null {
	const lu = lirePreference(cle(video));
	if (typeof lu !== 'string') return null;
	try {
		const { phrase, avant, texte } = JSON.parse(lu) as Partial<Brouillon>;
		return typeof phrase === 'string' && typeof avant === 'string' && typeof texte === 'string' ? { phrase, avant, texte } : null;
	} catch (erreur) {
		console.warn('Correction illisible', erreur);
		return null;
	}
}

type Oreille = (video: Id, brouillon: Brouillon | null) => void;
const oreilles = new Set<Oreille>();
/** Le volet quitté puis rouvert suit encore ce que le premier décide : la fin d'un envoi, « Annuler » sur un avis. */
export function suivreBrouillon(oreille: Oreille): () => void {
	oreilles.add(oreille);
	return () => { oreilles.delete(oreille); };
}

export function noterBrouillon(video: Id, brouillon: Brouillon | null): void {
	noterPreference(cle(video), brouillon && JSON.stringify(brouillon));
	oreilles.forEach((oreille) => oreille(video, brouillon));
}
