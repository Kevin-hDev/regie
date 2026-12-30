// Ce qu'un cadre tiré dans le vide touche, et ce qui ne se verrait pas choisi faute de place.
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Vue } from './echelle.ts';
import type { Cible } from './gestes.ts';
import { rangees } from './rangees.ts';

export const FILM = 'film';
export const SOUS_TITRES = 'sous-titres';
export const rangeeDessus = (rang: number): string => `dessus ${rang}`;

/** Ce que porte chaque rangée de l'écran, d'après le nom qu'elle a dans la page (`data-rangee`). */
export function parRangee(poses: Cible[]): Map<string, Cible[]> {
	const faites = new Map<string, Cible[]>(rangees(poses.filter((un) => 'dessus' in un)).map((rangee, rang) => [rangeeDessus(rang), rangee]));
	for (const un of poses) {
		if ('dessus' in un || un.genre === 'transition') continue;
		const nom = un.genre === 'son' ? un.piste : un.genre === 'plan' ? FILM : SOUS_TITRES;
		const rangee = faites.get(nom);
		if (rangee === undefined) faites.set(nom, [un]); else rangee.push(un);
	}
	return faites;
}

/** `haut` et `bas` en pixels, `deS` et `aS` en secondes. */
type Etendue = { haut: number; bas: number };
export function dansLeCadre(rangs: (Etendue & { poses: Cible[] })[], { haut, bas, deS, aS }: Etendue & { deS: number; aS: number }): Id[] {
	const touches = rangs.filter((rang) => rang.bas > haut && rang.haut < bas).flatMap(({ poses }) => poses.filter(({ debutS, finS }) => finS > deS && debutS < aS));
	return [...new Set(touches.map(({ id }) => id))];
}

/** Les choisis sans bouton, réunis quand ils se suivent : 500 plans choisis d'un coup ne font qu'une bande. */
export function bandes(poses: Cible[], choisis: ReadonlySet<Id>, montres: ReadonlySet<Id>, { deS, aS }: Vue, pxParS: number): { debutS: number; finS: number }[] {
	const faites: { debutS: number; finS: number }[] = [];
	for (const { id, debutS, finS } of poses.toSorted((a, b) => a.debutS - b.debutS)) {
		if (!choisis.has(id) || montres.has(id) || finS <= deS || debutS >= aS) continue;
		const avant = faites.at(-1);
		if (avant !== undefined && (debutS - avant.finS) * pxParS < 1) avant.finS = Math.max(avant.finS, finS);
		else faites.push({ debutS, finS });
	}
	return faites;
}
