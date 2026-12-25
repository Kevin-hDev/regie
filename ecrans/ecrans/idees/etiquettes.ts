import { ETIQUETTE_CARACTERES, ETIQUETTES_MAX } from '../../plateforme/contrat/bornes.ts';
import { pourChercher } from '../../textes/francais.ts';

/** « bois, Cuisine » : la première de deux qui se confondent reste, telle qu'écrite. */
export function lireEtiquettes(texte: string): string[] {
	const gardees = new Map<string, string>();
	for (const brute of texte.split(',')) {
		const etiquette = brute.trim();
		const cle = pourChercher(etiquette);
		if (cle !== '' && !gardees.has(cle)) gardees.set(cle, etiquette);
	}
	return [...gardees.values()];
}

/** Trop nombreuses, ou une trop longue, par caractère comme le moteur les compte. */
export const tropDEtiquettes = (etiquettes: string[]): boolean => etiquettes.length > ETIQUETTES_MAX || etiquettes.some((une) => [...une].length > ETIQUETTE_CARACTERES);
