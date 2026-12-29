// Où se rangent les images d'une planche, et ce qui s'écrit sous chacune.
import { IMAGES_BANDE_PX } from '../../plateforme/contrat/bornes.ts';

/** Autant de colonnes qu'il en faut pour que la planche soit la plus proche d'un carré. */
export function colonnes(total: number, largeur: number, hauteur: number): number {
	const ecart = (c: number) => Math.abs(Math.log((c * largeur) / (Math.ceil(total / c) * (hauteur + IMAGES_BANDE_PX))));
	return Array.from({ length: total }, (_, i) => i + 1).reduce((mieux, c) => (ecart(c) < ecart(mieux) ? c : mieux));
}

/** `0:05,0` : minutes, secondes, dixième. */
export function instantEcrit(secondes: number): string {
	const dixiemes = Math.round(secondes * 10);
	return `${Math.floor(dixiemes / 600)}:${String(Math.floor(dixiemes / 10) % 60).padStart(2, '0')},${dixiemes % 10}`;
}
