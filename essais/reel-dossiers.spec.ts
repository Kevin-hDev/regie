// Deux dossiers ajoutés, sur les vraies commandes : une vidéo prête quitte « À finir », et chaque dossier garde ses vidéos.
import { expect, type Page } from '@playwright/test';
import { suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const rubrique = (page: Page, nom: string) => page.getByRole('navigation', { name: 'Rubriques' }).getByRole('link', { name: nom });
const lignes = (page: Page) => page.locator('.ligne-video b');

test('ranger les vidéos du second dossier en « Prête » ne les mélange pas au premier', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Cuisine/Pain/montage.mp4');
	reel.film('Jardin/Radis/montage.mp4');
	reel.film('Jardin/Tomates/montage.mp4');
	await reel.preparer('Cuisine', 'dossier');
	const [lieu] = await reel.deposer('Jardin');
	await reel.agir<'ajouter_source'>({ type: 'ajouter_source', lieu: lieu!, nom: 'Jardin', decoupe: 'dossier', ignores: [] });

	await page.goto(`${reel.adresse}/#/videos/a-trier`);
	await expect(lignes(page)).toHaveCount(3);
	await page.getByRole('button', { name: /^Dossier : / }).click();
	await page.getByRole('menuitemradio', { name: 'Jardin' }).click();
	await expect(lignes(page)).toHaveCount(2);
	await page.getByRole('checkbox', { name: 'Tout choisir' }).click();
	await page.getByRole('toolbar', { name: 'Actions' }).getByRole('button', { name: 'En cours' }).click();
	await page.getByRole('menuitem', { name: 'Prête', exact: true }).click();
	await expect(rubrique(page, 'Prêtes')).toHaveText('Prêtes2');
	await expect(rubrique(page, 'À finir')).toHaveText('À finir');

	await rubrique(page, 'Prêtes').click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Prêtes');
	// Triées par date, et les deux films naissent au même instant : l'ordre ne compte pas.
	await expect.poll(async () => (await lignes(page).allInnerTexts()).sort()).toEqual(['Radis', 'Tomates']);
	await page.getByRole('button', { name: /^Dossier : / }).click();
	await page.getByRole('menuitemradio', { name: 'Cuisine' }).click();
	await expect(lignes(page)).toHaveCount(0);
	await expect(rubrique(page, 'À trier')).toHaveText('À trier1');
	expect(erreurs).toEqual([]);
});
