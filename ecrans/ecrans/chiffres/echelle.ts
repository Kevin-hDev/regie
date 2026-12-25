// L'échelle d'un graphique : des graduations rondes, à partir de zéro.
export type Echelle = { graduations: number[]; /** De 0 (en bas) à 1 (en haut). */ place: (valeur: number) => number; parDix: boolean };

const PARTS = 4;
const ECART_ENORME = 20;

function pasRond(brut: number, entier: boolean): number {
	const dizaine = 10 ** Math.floor(Math.log10(brut));
	const pas = ([1, 2, 2.5, 5, 10].find((un) => un * dizaine >= brut && (!entier || Number.isInteger(un * dizaine))) ?? 10) * dizaine;
	return entier ? Math.max(1, pas) : pas;
}

/** `entier` : des vues ne se comptent pas à moitié. `permisParDix` : quand une sortie dépasse de loin les autres, chaque trait vaut dix fois le précédent, sinon toutes les autres s'écrasent en bas. Sauf avec un zéro, qui n'a pas de place sur une telle échelle. */
export function echelleDe(valeurs: number[], { entier, permisParDix }: { entier: boolean; permisParDix: boolean }): Echelle {
	const haut = Math.max(...valeurs, 0);
	if (haut === 0) return { graduations: [0, 1], place: () => 0, parDix: false };
	const triees = [...valeurs].sort((a, b) => a - b);
	const milieu = triees[Math.floor(triees.length / 2)];
	if (permisParDix && triees[0] > 0 && haut / milieu > ECART_ENORME) {
		const [debut, fin] = [Math.floor(Math.log10(Math.max(1, triees[0]))), Math.ceil(Math.log10(haut))];
		return { graduations: Array.from({ length: fin - debut + 1 }, (_, rang) => 10 ** (debut + rang)), place: (valeur) => (Math.log10(Math.max(valeur, 10 ** debut)) - debut) / (fin - debut), parDix: true };
	}
	const pas = pasRond(haut / PARTS, entier);
	const fin = Math.ceil(haut / pas) * pas;
	return { graduations: Array.from({ length: Math.round(fin / pas) + 1 }, (_, rang) => Math.round(rang * pas * 1000) / 1000), place: (valeur) => valeur / fin, parDix: false };
}
