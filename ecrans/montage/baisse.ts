// La musique qui baisse sous la voix : elle descend dès qu'on parle, attend un silence, puis remonte. Le moteur fait le même
// calcul pour le fichier, essayé sur les mêmes valeurs (`crates/commandes/src/montages/vecteurs-baisse.json`).
const DESCENTE_S = 0.3;
const ATTENTE_S = 0.5;
const REMONTEE_S = 0.8;
const entre0et1 = (valeur: number) => Math.max(0, Math.min(1, valeur));

/** 0 : la musique est à son volume. 1 : elle a baissé de tout ce qui est réglé. `voix` : les passages parlés, dans l'ordre. */
export function partDeBaisse(voix: readonly (readonly [number, number])[], t: number): number {
	const rang = voix.findLastIndex(([debut]) => debut < t);
	if (rang === -1) return 0;
	const [debut, fin] = voix[rang];
	// Quand la remontée d'avant n'était pas finie, la descente repart de là où elle en était.
	const depart = rang === 0 ? 0 : entre0et1(1 - (debut - (voix[rang - 1][1] + ATTENTE_S)) / REMONTEE_S);
	if (t <= fin + ATTENTE_S) return Math.min(1, depart + (t - debut) / DESCENTE_S);
	return Math.max(0, Math.min(1, depart + (fin + ATTENTE_S - debut) / DESCENTE_S) - (t - fin - ATTENTE_S) / REMONTEE_S);
}

/** À multiplier au volume de la musique. */
export const gainDeBaisse = (baisseDb: number, part: number): number => 10 ** ((-baisseDb * part) / 20);
