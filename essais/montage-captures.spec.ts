// L'écran de montage à toutes ses largeurs, à regarder ; et la fluidité d'un montage très chargé.
import { expect, test } from '@playwright/test';
import { montage, morceau, parSeconde, partie, piste, tirer } from './montageDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';

const PISTES = [
	piste('p1', partie('a', 'matin', 0, { duree_s: 7, fondu_debut_s: 1, fondu_fin_s: 1.5 }), partie('c', 'marche', 6, { duree_s: 6, fondu_debut_s: 1 })),
	piste('p2', partie('b', 'pluie', 5, { duree_s: 6, volume: [{ t: 0, db: -19 }, { t: 2, db: -6 }, { t: 4, db: -20 }] })),
];
const LONG = 'Une très longue nuit sans sommeil '.repeat(6).slice(0, 200);

for (const [largeur, hauteur] of [[640, 900], [1100, 760], [1600, 960]]) {
	test(`${largeur} pixels : rien ne dépasse, dans la liste, les réglages et les pistes agrandies`, async ({ page }) => {
		const erreurs = suivreErreurs(page);
		await page.setViewportSize({ width: largeur, height: hauteur });
		await montage(page, { pistes: PISTES });
		await jouer(page);
		await expect(page.locator('.morceau .onde path')).toHaveCount(3);
		await expect(page.locator('.piste.image img')).toHaveCount(12);
		const nom = (vue: string) => `montage-${vue}-${largeur}`;
		const deborde = () => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
		await capture(page, nom('liste'));
		expect(await deborde()).toBeLessThanOrEqual(0);
		await morceau(page, 'b').click();
		await expect(page.getByRole('heading', { name: 'Pluie fine' })).toBeVisible();
		await capture(page, nom('reglages'));
		await sansFauteGrave(page);
		const vide = () => page.locator('.pistes-defile').evaluate((zone) => zone.clientHeight - zone.firstElementChild!.clientHeight);
		const rail = async () => (await page.locator('.piste.voix .rail').boundingBox())!.height;
		const avant = await rail();
		await page.getByRole('separator', { name: 'Hauteur des pistes' }).press('End');
		await expect.poll(rail).toBeGreaterThan(avant * 1.3);
		expect(await vide()).toBeLessThan(10);
		await bouton(page, 'Agrandir les pistes').click();
		// Le texte d'une piste vide suit la vue, au début de la bande comme plus loin.
		const texte = page.locator('.piste.couverture .dans-rail > span');
		for (const part of [0.4, 0]) {
			await page.locator('.pistes-defile').evaluate((zone, ou) => { zone.scrollLeft = zone.scrollWidth * ou; }, part);
			await expect(texte).toBeInViewport({ ratio: 0.95 });
		}
		await capture(page, nom('agrandies'));
		expect(await deborde()).toBeLessThanOrEqual(0);
		expect(erreurs).toEqual([]);
	});
}

test('les volets Couverture et Légende, à regarder', async ({ page }) => {
	await montage(page, { pistes: PISTES, onglet: 'couverture' });
	await jouer(page);
	await page.getByRole('button', { name: /^L.image à/ }).click();
	await page.getByRole('button', { name: /bibliothèque/ }).click();
	await expect(page.locator('.images-bibliotheque')).toBeVisible();
	await capture(page, 'montage-couverture');
	await sansFauteGrave(page);
	await page.getByRole('tab', { name: 'Légende' }).click();
	await expect(page.getByRole('tabpanel', { name: 'Légende' })).toBeVisible();
	await capture(page, 'montage-legende');
	await sansFauteGrave(page);
});

test('un titre de 200 caractères reste dans sa place, sur la piste comme dans les réglages', async ({ page }) => {
	await montage(page, { pistes: PISTES, regler: (etat) => { etat.musique.morceaux[0] = { ...etat.musique.morceaux[0], titre: LONG }; } });
	await jouer(page);
	await morceau(page, 'a').click();
	for (const zone of ['.volet', '.morceau']) expect(await page.locator(zone).first().evaluate((une) => une.scrollWidth - une.clientWidth), zone).toBeLessThanOrEqual(1);
	await capture(page, 'montage-titre-long');
});

test('60 morceaux sur 8 pistes : le glissement suit la souris', async ({ page }) => {
	const morceaux = ['matin', 'pluie', 'marche'];
	const pistes = Array.from({ length: 8 }, (_, rang) => piste(`p${rang}`, ...Array.from({ length: rang < 4 ? 8 : 7 }, (_, place) => partie(`m${rang}-${place}`, morceaux[(rang + place) % 3], place * 1.5, { duree_s: 1.4, fondu_fin_s: 0.2 }))));
	const { envois } = await montage(page, { pistes });
	await jouer(page);
	await expect(page.locator('.morceau .onde path')).toHaveCount(60);
	const s = await parSeconde(page);
	await page.evaluate(() => {
		const images: number[] = [];
		(window as unknown as { images: number[] }).images = images;
		const voir = (instant: number) => { images.push(instant); requestAnimationFrame(voir); };
		requestAnimationFrame(voir);
	});
	await tirer(page, morceau(page, 'm3-2'), 4 * s, 0, { tenir: true, pas: 120 });
	const images = await page.evaluate(() => (window as unknown as { images: number[] }).images);
	await page.mouse.up();
	const durees = images.slice(1).map((instant, rang) => instant - images[rang]).sort((une, autre) => une - autre);
	const mesure = { images: durees.length, 'moyenne (ms)': durees.reduce((total, une) => total + une, 0) / durees.length, 'au 95e centile (ms)': durees[Math.floor(durees.length * 0.95)], 'la plus longue (ms)': durees.at(-1)! };
	console.table(Object.fromEntries(Object.entries(mesure).map(([nom, valeur]) => [nom, Math.round(valeur * 10) / 10])));
	expect(durees.length).toBeGreaterThan(20);
	// Trente images par seconde, sur des écrans non construits et pendant que d'autres essais tournent.
	expect(mesure['au 95e centile (ms)']).toBeLessThan(34);
	await expect.poll(() => envois('changer_musique').length).toBe(1);
});
