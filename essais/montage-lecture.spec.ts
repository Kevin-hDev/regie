// Le lecteur d'un montage dans un vrai navigateur : l'image suit le son, un saut est immédiat, et tout se referme.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import type { Page } from '@playwright/test';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { HERTZ } from '../ecrans/son/contexte.ts';
import { FILM, horsDesTrous, imageDuFilm, plan, son } from './montage/film.ts';
import type { Essai } from './montage/page.tsx';
import { compterCeQuiReste, fichier, servir, type Reste } from './montageFichiers.ts';
import { expect, test } from './page.ts';

declare const [essai, reste]: [Essai, Reste['reste']];
const PAGE = `/@fs${path.resolve('essais/montage/page.html')}`;

const IPS = 30;
/** L'image attendue à l'instant du son, moins celle qui est peinte. */
const ecarts = (releves: { son: number; peinte: number }[], imageDe = imageDuFilm, rythme = 1) => horsDesTrous(releves).vus.map(({ son, peinte }) => Math.floor(Math.max(0, son) * rythme * IPS + 1e-6) - imageDe(peinte));
const lire = (page: Page) => page.getByRole('button', { name: 'Lire' }).click();
/** Va à `t` et rend le temps, en millisecondes, jusqu'à voir l'image de ce rang. */
const sauter = (page: Page, t: number, rang: number) => page.evaluate(async ({ t, rang }) => {
	const depart = performance.now();
	essai.lecteur.aller(t);
	while (essai.peinte() !== rang) {
		if (performance.now() - depart > 3000) return Infinity;
		await new Promise(requestAnimationFrame);
	}
	return performance.now() - depart;
}, { t, rang });
const avec = (suite: Partial<MontageVu>, montage: Partial<MontageVu['montage']> = {}): MontageVu => ({ ...FILM, ...suite, montage: { ...FILM.montage, ...montage } });

test.beforeEach(async ({ page }) => {
	await compterCeQuiReste(page);
	await servir(page);
	await page.goto(PAGE);
	await page.evaluate((vu) => essai.monter(vu), FILM);
	await page.waitForFunction(() => essai.lecteur?.pret);
});

test('trois plans et deux sons : l’image ne s’écarte jamais du son de plus d’une image, puis la lecture reprend du début', async ({ page }) => {
	const releves = page.evaluate(() => essai.relever());
	await lire(page);
	const lus = await releves;
	const deja = ecarts(lus);
	console.log(`écart image-son : ${lus.length} relevés, ${new Set(lus.map(({ peinte }) => peinte)).size} images sur 165, de ${Math.min(...deja)} à ${Math.max(...deja)}, ${deja.filter((ecart) => ecart !== 0).length} non nuls`);
	expect(Math.max(...deja.map(Math.abs))).toBeLessThanOrEqual(1);
	expect(new Set(lus.map(({ peinte }) => peinte)).size, 'images vues sur 165').toBeGreaterThan(140 - horsDesTrous(lus).sautees);
	// Chaque seconde de son part sur une trame entière, à un nombre entier de demi-secondes du départ : tous les bords de ce montage y sont.
	const poses = await page.evaluate(() => essai.poses);
	for (const { trame } of poses) expect(Math.abs((trame - poses[0].trame) / 24_000 - Math.round((trame - poses[0].trame) / 24_000)) * 24_000).toBeLessThan(1e-3);
	expect(Math.abs(poses[0].trame - Math.round(poses[0].trame))).toBeLessThan(1e-3);
	expect(await page.evaluate(() => [essai.lecteur.instant(), essai.peinte(), essai.lecteur.panne])).toEqual([5.5, 209, false]);

	await page.evaluate(() => { essai.poses.length = 0; essai.lecteur.changerVitesse(2); });
	const vite = page.evaluate(() => essai.relever());
	await lire(page);
	const encore = await vite;
	expect(Math.max(...ecarts(encore, imageDuFilm, 2).map(Math.abs)), 'deux fois plus vite').toBeLessThanOrEqual(2);
	expect(await page.evaluate(() => essai.poses[0].allure)).toBe(2);
});

test('la page figée deux secondes : le son continue, et l’image se recale aussitôt', async ({ page }) => {
	const releves = page.evaluate(() => essai.relever());
	await lire(page);
	await page.waitForFunction(() => essai.lecteur.instant() > 1);
	await page.evaluate(() => { const fin = performance.now() + 2000; while (performance.now() < fin); });
	const lus = await releves;
	expect(horsDesTrous(lus).sautees).toBeGreaterThan(50);
	expect(Math.max(...ecarts(lus).map(Math.abs))).toBeLessThanOrEqual(1);
	expect(lus.at(-1)!.son).toBeGreaterThan(5);
});

test('un saut montre son image tout de suite ; dix en une seconde, la dernière', async ({ page }) => {
	const temps: number[] = [];
	for (const [t, rang] of [[4.7, 186], [0.4, 72], [3.4, 42], [1.9, 117], [5.4, 207], [0, 60]]) temps.push(await sauter(page, t, rang));
	console.log('temps des sauts, en ms :', temps.map(Math.round).join(', '));
	expect(Math.max(...temps)).toBeLessThan(300);

	await lire(page);
	await page.waitForFunction(() => essai.enCours() > 0);
	const pire = await page.evaluate(async () => {
		const pire = { images: 0, decodeurs: 0 };
		for (const t of [4.7, 0.4, 3.4, 1.9, 5.2, 0.1, 2.2, 4.1, 1, 0.5]) {
			essai.poses.length = 0;
			essai.lecteur.aller(t);
			await new Promise((suite) => setTimeout(suite, 100));
			const { images, decodeurs } = reste();
			[pire.images, pire.decodeurs] = [Math.max(pire.images, images), Math.max(pire.decodeurs, decodeurs)];
		}
		return pire;
	});
	console.log('au plus fort de dix sauts en une seconde :', pire);
	expect(pire.decodeurs).toBeLessThanOrEqual(4);
	expect(pire.images).toBeLessThanOrEqual(24);
	const lus = await page.evaluate(() => essai.relever());
	// Tant que le son du dernier saut n'est pas parti, l'image attend sur celle qu'on a demandée.
	expect(Math.max(...ecarts(lus.map(({ son, peinte }) => ({ son: Math.max(0, son) + 0.5, peinte }))).map(Math.abs))).toBeLessThanOrEqual(1);
});

test('changer un plan pendant qu’il joue : l’horloge continue, et le nouveau plan prend la place', async ({ page }) => {
	const releves = page.evaluate(() => essai.relever());
	await lire(page);
	await page.waitForFunction(() => essai.lecteur.instant() > 0.7);
	const nouveau = avec({}, { revision: 2, plans: [plan('semis', 'longue', 4, 2), ...FILM.montage.plans.slice(1)] });
	await page.evaluate((vu) => essai.changer(vu), nouveau);
	const lus = horsDesTrous(await releves).vus;
	// Le nouveau premier plan porte les rangs 120 à 179 : avant deux secondes, ils ne sont qu'à lui.
	const bascule = lus.findIndex(({ peinte }) => peinte >= 120);
	expect(lus[bascule].son).toBeLessThan(1.2);
	const nouvelle = (son: number) => (rang: number) => (son < 2 + 1 / IPS && rang >= 120 && rang < 180 ? rang - 120 : imageDuFilm(rang));
	for (const [n, releve] of lus.entries()) {
		// Entre l'ancien et le nouveau, l'image attend le premier décodage : l'ancienne reste.
		if (n < bascule && releve.son > 0.7) continue;
		expect(Math.abs(ecarts([releve], n < bascule ? imageDuFilm : nouvelle(releve.son))[0]), JSON.stringify(releve)).toBeLessThanOrEqual(1);
	}
	// Le son aussi vient du nouveau plan, quatre secondes plus loin dans le fichier.
	const poses = await page.evaluate(() => essai.poses);
	const wav = readFileSync(fichier('longue.wav'));
	const duNouveau = poses.filter(({ trame, premier }) => {
		const place = Math.round(trame - poses[0].trame);
		return place > 0.7 * HERTZ && place < 2 * HERTZ && premier === wav.readInt16LE(44 + (4 * HERTZ + place) * 4) / 32_768;
	});
	expect(duNouveau.length).toBeGreaterThan(0);
});

test('en route : couper le son, changer de vitesse, s’arrêter', async ({ page }) => {
	const niveau = () => page.evaluate(() => essai.niveau());
	await lire(page);
	await expect.poll(niveau).toBeGreaterThan(0.05);
	await page.evaluate(() => essai.lecteur.changerMuet());
	await expect.poll(niveau).toBeLessThan(0.001);
	expect(await page.evaluate(() => [essai.lecteur.muet, essai.lecteur.lecture])).toEqual([true, true]);
	const [avant, apres] = await page.evaluate(() => { const avant = essai.lecteur.instant(); essai.lecteur.changerVitesse(1.5); return [avant, essai.lecteur.instant()]; });
	expect(Math.abs(apres - avant)).toBeLessThanOrEqual(1 / IPS);
	await page.waitForFunction((depuis) => essai.poses.at(-1)!.allure === 1.5 && essai.lecteur.instant() > depuis + 0.3, apres);
	expect(await niveau(), 'toujours coupé').toBeLessThan(0.001);
	await page.evaluate(() => essai.lecteur.changerMuet());
	await expect.poll(niveau).toBeGreaterThan(0.05);

	await page.getByRole('button', { name: 'Pause' }).click();
	const [instant, image] = await page.evaluate(() => [essai.lecteur.instant() * 30, essai.peinte()]);
	expect(instant).toBeCloseTo(Math.round(instant), 6);
	await expect.poll(() => page.evaluate(() => essai.peinte())).toBe([image, image + 1].find((rang) => imageDuFilm(rang) === Math.round(instant)));
	await expect.poll(niveau).toBeLessThan(0.001);
	expect(await page.evaluate(() => essai.lecteur.instant() * 30), 'l’horloge est arrêtée').toBe(instant);
});

test('des sons sans image, dont la fin tombe entre deux images : « Lire » à la fin repart du début', async ({ page }) => {
	const sons = avec({}, { revision: 2, plans: [], pistes: [{ id: 'pv', sorte: 'voix', coupee: false, parties: [son('consigne', 'voix', 0, 2.49)] }] });
	await page.evaluate((vu) => { essai.changer(vu); }, sons);
	await page.waitForFunction(() => essai.lecteur.dureeS <= 2.5);
	await page.evaluate(() => essai.lecteur.aller(2.2));
	await lire(page);
	await page.waitForFunction(() => essai.lecteur.instant() > 2.4 && !essai.lecteur.lecture);
	await lire(page);
	await page.waitForFunction(() => essai.lecteur.lecture && essai.lecteur.instant() > 0.2 && essai.lecteur.instant() < 2);
});

test('fermer pendant la lecture : ni image, ni décodeur, ni son ne reste', async ({ page }) => {
	await lire(page);
	await page.waitForFunction(() => essai.lecteur.instant() > 1.3);
	expect(await page.evaluate(() => reste().images * reste().textures)).toBeGreaterThan(0);
	await page.evaluate(() => essai.retirer());
	// Bien moins que les quatre secondes de son déjà posées.
	await expect.poll(() => page.evaluate(() => ({ ...reste(), sons: essai.enCours() })), { timeout: 1000 }).toEqual({ textures: 0, images: 0, decodeurs: 0, sons: 0 });
	const poses = await page.evaluate(() => essai.poses.length);
	await page.waitForTimeout(500);
	expect(await page.evaluate(() => essai.poses.length)).toBe(poses);
});

test('une image ou un son illisible arrête la lecture et se dit ; réparé, on repart', async ({ page }) => {
	const sansImage = avec({ medias: { ...FILM.medias, autre: { ...FILM.medias.autre!, legere: 'absent.mp4' } } });
	const sansSon = avec({ sons: FILM.sons.map((son) => (son.media === 'voix' ? { ...son, adresse: 'absent.wav' } : son)) });
	for (const casse of [sansImage, sansSon]) {
		await page.evaluate((vu) => essai.changer(vu), casse);
		await lire(page);
		await page.waitForFunction(() => essai.lecteur.panne && !essai.lecteur.lecture);
		await expect.poll(() => page.evaluate(() => essai.enCours()), { timeout: 1000 }).toBe(0);
		await page.evaluate((vu) => { essai.changer(vu); }, FILM);
		await page.waitForFunction(() => !essai.lecteur.panne);
		expect(await sauter(page, 0, 60)).toBeLessThan(3000);
	}
});

test('la carte graphique perdue se dit, et l’image revient avec elle', async ({ page }) => {
	await sauter(page, 2.5, 15);
	await page.evaluate(() => {
		const perte = document.querySelector('canvas')!.getContext('webgl2')!.getExtension('WEBGL_lose_context')!;
		Object.assign(window, { perte });
		perte.loseContext();
	});
	await page.waitForFunction(() => essai.lecteur.panne);
	await page.evaluate(() => (window as unknown as { perte: WEBGL_lose_context }).perte.restoreContext());
	await page.waitForFunction(() => !essai.lecteur.panne && essai.lecteur.pret && essai.peinte() === 15);
	expect(await page.evaluate(() => essai.lecteur.instant())).toBe(2.5);
});
