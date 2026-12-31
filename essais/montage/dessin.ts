// Dans la page des essais, jamais dans l'appli : peint un montage dont les médias sont des couleurs, et rend les points demandés.
import type { Taille } from '../../ecrans/montage/cadrage.ts';
import { chargerPolicesDe } from '../../ecrans/montage/chargerPolices.ts';
import { couches } from '../../ecrans/montage/couches.ts';
import { peintre } from '../../ecrans/montage/peintre.ts';
import type { Montage } from '../../ecrans/plateforme/contrat/Montage.ts';

export type Point = [x: number, y: number];
export type Boite = { g: number; h: number; d: number; b: number };
/** `points` : en part du cadre. `boite` : ce qui n'a pas la couleur du premier point, en parts du cadre. `encre` : combien de points. */
export type Vue = { points: number[][]; boite: Boite | null; encre: number };

/** Un média dont l'`id` n'est pas ici est une mire : rouge, vert ; bleu, blanc. */
const TEINTES: Record<string, string> = { rouge: '#ff0000', bleu: '#0000ff', gris: '#646464', noir: '#000000', voile: '#00ff0080' };

function fabriquer(id: string): Promise<ImageBitmap> {
	const toile = new OffscreenCanvas(270, 480);
	const c = toile.getContext('2d')!;
	const carres: [string, number, number, number, number][] = id === 'cible' ? [['#000', 0, 0, 1, 1], ['#fff', 0.25, 0.25, 0.5, 0.5]]
		: TEINTES[id] ? [[TEINTES[id], 0, 0, 1, 1]] : [['#f00', 0, 0, 0.5, 0.5], ['#0f0', 0.5, 0, 0.5, 0.5], ['#00f', 0, 0.5, 0.5, 0.5], ['#fff', 0.5, 0.5, 0.5, 0.5]];
	for (const [couleur, x, y, l, h] of carres) { c.fillStyle = couleur; c.fillRect(x * 270, y * 480, l * 270, h * 480); }
	return createImageBitmap(toile, { premultiplyAlpha: 'premultiply' });
}

export async function dessiner(montage: Montage, instants: number[], points: Point[] = [[0.5, 0.5]], cadre: Taille = { l: 270, h: 480 }): Promise<Vue[]> {
	await chargerPolicesDe(montage);
	const images = new Map(await Promise.all(montage.medias.map(async ({ id }) => [id, await fabriquer(id)] as const)));
	const main = peintre(new OffscreenCanvas(cadre.l, cadre.h));
	const lus = new Uint8Array(cadre.l * cadre.h * 4);
	try {
		return instants.map((t) => {
			main.peindre(montage.format.fond, couches(montage, t, cadre).map((couche) => ({ couche, image: couche.sorte === 'image' ? images.get(couche.media)! : null })));
			main.lire('rgba', lus);
			const rendus = points.map(([x, y]) => { const ici = (Math.floor(y * cadre.h) * cadre.l + Math.floor(x * cadre.l)) * 4; return [...lus.subarray(ici, ici + 3)]; });
			const boite = { g: 1, h: 1, d: 0, b: 0 };
			let encre = 0;
			for (let y = 0; y < cadre.h; y++) for (let x = 0; x < cadre.l; x++) {
				const ici = (y * cadre.l + x) * 4;
				if (rendus[0].every((voie, rang) => Math.abs(lus[ici + rang] - voie) < 40)) continue;
				encre += 1;
				Object.assign(boite, { g: Math.min(boite.g, x / cadre.l), h: Math.min(boite.h, y / cadre.h), d: Math.max(boite.d, (x + 1) / cadre.l), b: Math.max(boite.b, (y + 1) / cadre.h) });
			}
			return { points: rendus, boite: encre > 0 ? boite : null, encre };
		});
	} finally {
		main.fermer();
		for (const image of images.values()) image.close();
	}
}
