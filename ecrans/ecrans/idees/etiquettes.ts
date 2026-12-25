import { ETIQUETTE_CARACTERES, ETIQUETTES_MAX } from '../../plateforme/contrat/bornes.ts';
import { pourChercher } from '../../textes/francais.ts';

/** « bois, Cuisine » : la première de deux qui se confondent reste, telle qu'écrite. */
export function lireEtiquettes(texte: string): string[] {
	const gardees = new Map<string, string>();
	for (const brute of texte.split(',')) {
		// Par caractère, comme le moteur les compte.
		const etiquette = [...brute.trim()].slice(0, ETIQUETTE_CARACTERES).join('').trim();
		const cle = pourChercher(etiquette);
		if (cle !== '' && !gardees.has(cle)) gardees.set(cle, etiquette);
	}
	return [...gardees.values()].slice(0, ETIQUETTES_MAX);
}
