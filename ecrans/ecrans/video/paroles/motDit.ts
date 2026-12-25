// Ce qui se dit à un instant de la vidéo.
import type { MotDit } from '../../../plateforme/contrat/MotDit.ts';
import type { Phrase } from '../../../plateforme/contrat/Phrase.ts';

/** Placée sur un mot, la vidéo peut s'arrêter juste avant : sans cette avance, c'est le mot précédent qui se marquerait. */
const AVANCE_S = 0.02;

export const texteDe = ({ mots }: Phrase): string => mots.map(({ texte }) => texte).join(' ');

/** Le rang de la dernière phrase commencée ; -1 avant la première. Elle garde la place dans la liste pendant un silence. */
export const phraseA = (phrases: Phrase[], instantS: number): number => phrases.findLastIndex(({ debut_s }) => debut_s <= instantS + AVANCE_S);

/** null : personne ne parle. Entre deux mots d'une phrase, le premier des deux reste marqué. */
export function motA(phrases: Phrase[], instantS: number): MotDit | null {
	const phrase = phrases[phraseA(phrases, instantS)];
	if (phrase === undefined || instantS >= phrase.fin_s) return null;
	return phrase.mots.findLast(({ debut_s }) => debut_s <= instantS + AVANCE_S) ?? null;
}
