// Ce qu'on écrit d'un texte pendant qu'il se dit ou qu'il arrive : quels mots, à quelle place, et ce qui distingue celui qui se dit.
import { large, lettresDe, motsDe, type Compose } from './composition.ts';
import type { Ligne } from './lignes.ts';

/** `vus` : combien de mots se voient, les autres gardant leur place ; 2,5 : le troisième paraît à moitié. `lettres` : combien se
 * voient. `dits` : pour chaque mot, à quel point il est celui qui se dit, de 0 à 1. */
export type Vu = { vus?: number; lettres?: number; dits?: number[] };
/** `x` : de sa première lettre. `vu` et `dit` : de 0 à 1. */
export type Morceau = { texte: string; x: number; y: number; l: number; vu: number; dit: number };

export function morceaux(c: OffscreenCanvasRenderingContext2D, { texte, lignes }: Compose, ecart: number, { vus = Infinity, lettres, dits }: Vu): Morceau[][] {
	const mots = motsDe(texte);
	const bout = lettres === undefined ? texte.length : (lettresDe(texte)[lettres - 1]?.fin ?? (lettres > 0 ? texte.length : 0));
	const entiers = Math.floor(vus);
	const parts: (Ligne & { vu: number; dit: number })[] = dits
		? mots.map((mot, rang) => ({ ...mot, vu: Math.max(0, Math.min(1, vus - rang)), dit: dits[rang] ?? 0 }))
		// Une ligne s'écrit d'un trait : la police y serre certaines lettres par-dessus les espaces.
		: [{ debut: 0, fin: entiers >= mots.length ? texte.length : (mots[entiers - 1]?.fin ?? 0), vu: 1, dit: 0 }, ...(vus > entiers && mots[entiers] ? [{ ...mots[entiers], vu: vus - entiers, dit: 0 }] : [])];
	return lignes.map((ligne) => parts.flatMap(({ vu, dit, ...part }) => {
		const [debut, fin] = [Math.max(part.debut, ligne.debut), Math.min(part.fin, ligne.fin, bout)];
		if (vu === 0 || debut >= fin) return [];
		const ecrit = texte.slice(debut, fin);
		const avant = debut === ligne.debut ? 0 : large(c, texte.slice(ligne.debut, debut), ecart) + ecart;
		return [{ texte: ecrit, x: ligne.x + avant, y: ligne.y, l: large(c, ecrit, ecart), vu, dit }];
	}));
}
