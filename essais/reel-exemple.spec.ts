// L'exemple sur les vraies commandes : y entrer, le parcourir, y laisser ses fichiers, en sortir sans les perdre.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const VIDEOS = 'donnees/exemple/Potager au balcon';

test("essayer l'exemple, regarder une vidéo, en sortir : ses propres fichiers sont gardés", async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await page.getByRole('button', { name: 'Essayer avec un exemple', exact: true }).click();
	await expect(page.getByText("Tu es dans l'exemple.")).toBeVisible();
	await capture(page, 'reel-exemple-accueil');
	await sansFauteGrave(page);

	await page.goto(`${reel.adresse}/#/videos/toutes`);
	const lignes = page.locator('.ligne-video');
	await expect(lignes).toHaveCount(8);
	const affichees = () => lignes.locator('img').evaluateAll((images) => images.filter((image) => (image as HTMLImageElement).naturalWidth > 0).length);
	// Toutes sauf l'idée, qui n'a qu'un script.
	await expect.poll(affichees, { timeout: 15_000 }).toBe(7);
	await capture(page, 'reel-exemple-toutes');

	await lignes.filter({ hasText: 'Tomates cerises en pot' }).dblclick();
	await expect(page.getByText('Le titre arrive trop tard.')).toBeVisible();
	await expect.poll(() => page.locator('video').evaluate((video) => (video as HTMLVideoElement).readyState), { timeout: 15_000 }).toBeGreaterThan(1);
	await capture(page, 'reel-exemple-video');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);

	reel.texte(`${VIDEOS}/Tomates cerises en pot/mes idées.txt`, 'À garder.');
	reel.film('donnees/exemple/Regie/videos/Ma vidéo.mp4');
	await page.goto(`${reel.adresse}/#/`);
	await page.getByRole('main').getByRole('button', { name: "Quitter l'exemple" }).click();
	await expect(page.locator('.avis')).toContainText('exemple-garde');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Bienvenue dans Régie');
	await capture(page, 'reel-exemple-quitte');

	expect(existsSync(reel.chemin('donnees/exemple'))).toBe(false);
	const [date] = readdirSync(reel.chemin('donnees/exemple-garde'));
	const garde = (relatif: string) => reel.chemin(`donnees/exemple-garde/${date}/${relatif}`);
	expect(readFileSync(garde('Potager au balcon/Tomates cerises en pot/mes idées.txt'), 'utf8')).toBe('À garder.');
	expect(Object.keys(reel.empreintes(`donnees/exemple-garde/${date}`))).toHaveLength(2);
	expect(existsSync(garde('Regie/videos/Ma vidéo.mp4'))).toBe(true);
});
