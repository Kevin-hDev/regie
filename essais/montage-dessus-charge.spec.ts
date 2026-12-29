// Trois vidéos à la fois, dans un vrai navigateur : chacune avance à sa cadence, et reste calée sur le son.
import path from 'node:path';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { FILM, horsDesTrous, plan } from './montage/film.ts';
import type { Essai } from './montage/page.tsx';
import { pose } from './montage/riche.ts';
import { compterCeQuiReste, servir } from './montageFichiers.ts';
import { expect, test } from './page.ts';

declare const essai: Essai;

test('un plan et deux vidéos posées dessus, à 30 images par seconde @charge', async ({ page }) => {
	const PAGE = `/@fs${path.resolve('essais/montage/page.html')}`;
	const DUREE_S = 2.8;
	// Toutes portent leur rang en huit bandes : le plan se lit au milieu du cadre, les deux autres en haut et en bas.
	const montage: MontageVu['montage'] = {
		...FILM.montage, pistes: [], plans: [plan('fond', 'longue', 0, DUREE_S)],
		dessus: [pose('haut', 0, DUREE_S, { sorte: 'media', media: 'autre', depart_s: 0, largeur: 0.3 }, { y: -0.34 }), pose('bas', 0, DUREE_S, { sorte: 'media', media: 'longue', depart_s: 4, largeur: 0.3 }, { y: 0.34 })],
	};
	await compterCeQuiReste(page);
	await servir(page);
	await page.goto(PAGE);
	await page.evaluate((vu) => essai.monter(vu), { ...FILM, montage });
	await page.waitForFunction(() => essai.lecteur?.pret);
	const releves = page.evaluate(async () => {
		const petite = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
		const toile = document.querySelector('canvas')!;
		const rang = (x: number, y: number, large: number) => {
			petite.drawImage(toile, x * toile.width, y * toile.height, large * toile.width, 4, 0, 0, 16, 1);
			const { data } = petite.getImageData(0, 0, 16, 1);
			return [0, 1, 2, 3, 4, 5, 6, 7].reduce((somme, bande) => somme + (data[(bande * 2 + 1) * 4] > 128 ? 2 ** bande : 0), 0);
		};
		const passage = () => new Promise(requestAnimationFrame);
		const lus: { son: number; rangs: number[] }[] = [];
		while (!essai.lecteur.lecture) await passage();
		const finir = essai.lecteur.suivre(() => { lus.push({ son: essai.lecteur.instant(), rangs: [rang(0, 0.5, 1), rang(0.35, 0.16, 0.3), rang(0.35, 0.84, 0.3)] }); });
		while (essai.lecteur.lecture) await passage();
		finir();
		return lus;
	});
	await page.getByRole('button', { name: 'Lire' }).click();
	const { vus, sautees } = horsDesTrous(await releves);
	const differentes = [0, 1, 2].map((couche) => new Set(vus.map(({ rangs }) => rangs[couche])).size);
	const ecarts = vus.flatMap(({ son, rangs }) => rangs.map((rang, couche) => Math.floor(son * 30 + 1e-6) - (rang - [0, 0, 120][couche])));
	console.log(`trois vidéos : ${differentes.join(', ')} images différentes sur ${DUREE_S * 30}, ${sautees} perdues dans un arrêt de la page, écart au son de ${Math.min(...ecarts)} à ${Math.max(...ecarts)}`);
	expect(Math.max(...ecarts.map(Math.abs))).toBeLessThanOrEqual(1);
	expect(Math.min(...differentes)).toBeGreaterThan(DUREE_S * 30 * 0.9 - sautees);
});
