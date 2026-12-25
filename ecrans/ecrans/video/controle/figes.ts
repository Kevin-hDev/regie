// Où poser les marques des images arrêtées sur la règle du temps, en pixels, sans qu'aucune en couvre une autre.
import type { Passage } from '../../../plateforme/contrat/Passage.ts';

export type Place = { gauche: number; large: number };

/** Chaque marque part de sa seconde et fait au moins `prise` de large ; trop serrées, elles s'écartent, puis se partagent la largeur. Les passages sont dans l'ordre du temps. */
export function placer(figes: Passage[], dureeS: number, largeur: number, prise: number): Place[] {
	if (dureeS <= 0 || largeur <= 0) return figes.map(() => ({ gauche: 0, large: 0 }));
	const pas = Math.min(prise, largeur / figes.length);
	const gauches: number[] = [];
	for (const { debut_s } of figes) gauches.push(Math.max((debut_s / dureeS) * largeur, (gauches.at(-1) ?? -pas) + pas));
	for (let rang = figes.length - 1; rang >= 0; rang -= 1) gauches[rang] = Math.min(gauches[rang], (gauches[rang + 1] ?? largeur) - pas);
	return figes.map(({ debut_s, fin_s }, rang) => ({ gauche: gauches[rang], large: Math.min(Math.max(pas, ((fin_s - debut_s) / dureeS) * largeur), (gauches[rang + 1] ?? largeur) - gauches[rang]) }));
}
