// L'exemple sur les vraies commandes : y entrer, le parcourir, y laisser ses fichiers, en sortir sans les perdre.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { PRETE, ilManque, repond } from './gestesControle.ts';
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

test("l'exemple montre une vidéo « Prête », et une autre où il reste à régler", async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await bouton(page, 'Essayer avec un exemple').click();
	await expect(page.getByText("Tu es dans l'exemple.")).toBeVisible();
	const ouvrir = async (titre: string) => {
		await page.goto(`${reel.adresse}/#/videos/toutes`);
		await page.locator('.ligne-video').filter({ hasText: titre }).dblclick();
	};

	await ouvrir('Radis en 25 jours');
	await expect(page.locator('.vers-controle')).toHaveText(PRETE, { timeout: 30_000 });
	await page.locator('.vers-controle').click();
	await repond(page, PRETE);
	await expect(page.locator('.reseaux-vises .etat')).toHaveText(['prête', 'prête']);
	const laisse = page.locator('.points > li[data-etat="ecarte"]');
	await expect(laisse).toContainText('Le dessin se comprend sans elles.');
	await expect(laisse).not.toContainText('Pas encore vérifié');
	await capture(page, 'reel-exemple-prete');
	await sansFauteGrave(page);

	await ouvrir('Tomates cerises en pot');
	await page.goto(`${page.url().split('?')[0]}?onglet=controle`);
	await ilManque(page, ['Volume du son', 'LUFS, attendu −14 à 1 près'], ['Musique', 'Régie ne sait pas laquelle'], ['Retours', '1 retour à traiter'],
		['Texte caché par les boutons', "c'est à toi de regarder"], ['Le titre arrive après la première image.', "c'est à toi de regarder"]);
	await capture(page, 'reel-exemple-a-finir');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});
