// Le lecteur, sa bande du bas, et l'avis qui se pose au-dessus.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { capture, sansFauteGrave } from './regard.ts';
import { bouton, jouer, lecture, ouvrir } from './videoDonnees.ts';

const boite = async (element: Locator) => (await element.boundingBox())!;

test('sous la vidéo, à droite : la vitesse, le son et le plein écran, rien d’autre', async ({ page }) => {
	await ouvrir(page);
	await jouer(page);
	const droite = page.locator('.commandes .cote');
	await expect(droite.getByRole('button')).toHaveCount(3);
	for (const nom of ['Vitesse : 1', 'Couper le son', 'Plein écran']) await expect(droite.getByRole('button', { name: nom })).toBeVisible();
	await expect(droite.getByRole('slider')).toHaveCount(0);
	await bouton(page, 'Couper le son').click();
	await expect(bouton(page, 'Remettre le son')).toBeVisible();
	expect(await page.evaluate(() => document.querySelector('video')!.muted)).toBe(true);
});

for (const [largeur, hauteur] of [[1280, 800], [640, 480], [390, 800]] as const) {
	test(`à ${largeur}, le temps se lit et rien ne déborde sous la vidéo`, async ({ page }) => {
		await page.setViewportSize({ width: largeur, height: hauteur });
		await ouvrir(page);
		await jouer(page);
		const temps = page.locator('.commandes > p');
		await expect(temps).toBeVisible();
		await expect(temps).toHaveText(/^0:00,0 \/ 0:12$/);
		const zone = await boite(page.locator('.commandes'));
		const posees = [await boite(temps)];
		for (const commande of await page.locator('.commandes button').filter({ visible: true }).all()) posees.push(await boite(commande));
		expect(posees).toHaveLength(8);
		for (const [rang, { x, y, width, height }] of posees.entries()) {
			expect(x).toBeGreaterThanOrEqual(zone.x);
			expect(x + width).toBeLessThanOrEqual(zone.x + zone.width);
			expect(y).toBeGreaterThanOrEqual(zone.y);
			expect(y + height).toBeLessThanOrEqual(zone.y + zone.height);
			for (const autre of posees.slice(rang + 1)) expect(x + width <= autre.x + 0.5 || autre.x + autre.width <= x + 0.5 || y + height <= autre.y + 0.5 || autre.y + autre.height <= y + 0.5).toBe(true);
		}
		const [cadre, scene] = [await boite(page.locator('.cadre')), await boite(page.locator('.scene'))];
		expect(cadre.height).toBeGreaterThan(100);
		expect(cadre.y + cadre.height).toBeLessThanOrEqual(scene.y + scene.height + 1);
		await capture(page, `lecteur-temps-${largeur}`);
	});
}

test('les images de la bande arrivent à leur place : la première ne bouge plus', async ({ page }) => {
	await page.addInitScript(() => {
		const largeurs = new Set<number>();
		(window as unknown as { largeurs: Set<number> }).largeurs = largeurs;
		new MutationObserver(() => {
			const image = document.querySelector('.piste.image img');
			if (image) largeurs.add(Math.round((image.getBoundingClientRect().width / image.closest('.rail')!.getBoundingClientRect().width) * 12));
		}).observe(document, { childList: true, subtree: true });
	});
	await ouvrir(page);
	await expect(page.locator('.piste.image img')).toHaveCount(12);
	expect(await page.evaluate(() => [...(window as unknown as { largeurs: Set<number> }).largeurs])).toEqual([1]);
});

test('des images impossibles à prendre : la bande le dit, et on y déplace toujours la lecture', async ({ page }) => {
	await page.addInitScript(() => { HTMLCanvasElement.prototype.toDataURL = () => { throw new DOMException('refusé', 'SecurityError'); }; });
	await ouvrir(page);
	await jouer(page);
	const rail = page.locator('.piste.image .rail');
	await expect(rail).toHaveText("Pas d'aperçu pour ce fichier");
	const { x, y, width, height } = await boite(rail);
	await page.mouse.click(x + width / 2, y + height / 2);
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(6, 0);
	await capture(page, 'video-sans-bande');
	await sansFauteGrave(page);
});

const enregistrer = async (page: Page) => {
	await page.keyboard.press('r');
	await page.keyboard.type('Couper');
	await page.keyboard.press('Enter');
	await expect(page.locator('.avis')).toContainText('Retour ajouté');
};
for (const [largeur, hauteur] of [[1280, 800], [640, 480]] as const) {
	test(`à ${largeur}, l’avis se pose au-dessus de la bande et des commandes`, async ({ page }) => {
		await page.setViewportSize({ width: largeur, height: hauteur });
		await ouvrir(page);
		await jouer(page);
		await enregistrer(page);
		const [avis, commandes, bande] = [await boite(page.locator('.avis')), await boite(page.locator('.commandes')), await boite(page.locator('.pistes'))];
		expect(avis.y + avis.height).toBeLessThanOrEqual(commandes.y);
		expect(commandes.y + commandes.height).toBeLessThanOrEqual(bande.y);
		await capture(page, `video-avis-${largeur}`);
		// Ailleurs, il redescend : tout en bas, ou, sans place pour l'aperçu, juste au-dessus de la barre des vidéos choisies.
		await page.evaluate(() => { location.hash = '#/videos/toutes'; });
		await expect(page.locator('.pistes')).toHaveCount(0);
		if (largeur === 640) await page.getByRole('option').first().locator('[data-case]').click();
		const bas = largeur === 640 ? (await boite(page.getByRole('toolbar'))).y : hauteur;
		const ecart = async () => { const { y, height } = await boite(page.locator('.avis')); return bas - y - height; };
		await expect.poll(async () => { const reste = await ecart(); return reste >= 0 && reste < 30; }).toBe(true);
	});
}

test('une lecture refusée par le navigateur se dit, avec quoi faire', async ({ page }) => {
	await page.addInitScript(() => { HTMLMediaElement.prototype.play = () => Promise.reject(new DOMException('refusé', 'NotAllowedError')); });
	await ouvrir(page);
	await jouer(page);
	await page.keyboard.press('Space');
	await expect(page.locator('.avis')).toContainText('Appuie sur le bouton Lire');
});

for (const [cas, avant] of [['au début', 0], ['plus loin', 3]] as const) {
	test(`le fichier change pendant un déplacement, ${cas} : l’instant affiché est celui de l’image`, async ({ page }) => {
		await ouvrir(page);
		await jouer(page);
		if (avant > 0) {
			await page.evaluate((instant) => { document.querySelector('video')!.currentTime = instant; }, avant);
			await expect.poll(async () => (await lecture(page)).instant).toBe(avant);
		}
		// Dans la même tâche : le déplacement n'a pas le temps de finir.
		await page.evaluate(() => {
			document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', shiftKey: true, bubbles: true, cancelable: true }));
			document.querySelector('video')!.src = '/m/horizontal.webm';
		});
		await expect.poll(() => page.evaluate(() => { const video = document.querySelector('video')!; return video.videoWidth === 640 && !video.seeking && video.readyState >= 2; })).toBe(true);
		const { instant } = await lecture(page);
		await expect(page.locator('.commandes .instant')).toHaveText(`0:0${Math.floor(instant)},0`);
		expect(instant).toBe(avant + 5);
	});
}

test('quitter la vidéo lâche son fichier : il ne continue pas à se charger', async ({ page }) => {
	await ouvrir(page);
	await jouer(page);
	const video = (await page.locator('video').elementHandle())!;
	await page.goto('/#/reglages');
	await expect(page.locator('video')).toHaveCount(0);
	// 0 : le navigateur n'a plus rien à lire (NETWORK_EMPTY).
	await expect.poll(() => video.evaluate((quittee) => (quittee as HTMLVideoElement).networkState)).toBe(0);
});
