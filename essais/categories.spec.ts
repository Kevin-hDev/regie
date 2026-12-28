// Les catégories des réglages : la colonne, le menu quand la place manque, et la taille du texte. Banc joué.
import { bancJoue, demarrage } from './bancJoue.ts';
import { atelier } from './donneesEcrans.ts';
import { expect, test, type Page } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const NOMS = ['Général', 'Apparence', 'Dossiers', 'Comptes', 'Vidéos', 'Connexions', 'IA', 'Historique et version'];
const colonne = (page: Page) => page.getByRole('navigation', { name: 'Catégorie de réglages' });
const ouvrir = async (page: Page, adresse = 'reglages') => { await bancJoue(page, { demarrage: demarrage(atelier()), videos: [], historique: [], travaux: [] }); await page.goto(`/#/${adresse}`); };

test('chaque catégorie s’ouvre, se lit depuis le haut, et le retour arrière la retrouve', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ouvrir(page);
	await expect(colonne(page).getByRole('link')).toHaveText(NOMS);
	for (const nom of NOMS) {
		await colonne(page).getByRole('link', { name: nom }).click();
		await expect(colonne(page).locator('[aria-current="page"]')).toHaveText(nom);
		await expect(page.locator('.reglages > section').first()).toBeVisible();
		expect(await page.locator('main').evaluate((main) => { const haut = main.scrollTop; main.scrollTo(0, main.scrollHeight); return haut; })).toBe(0);
		await expect(page.locator('.barre a[aria-current="page"]')).toHaveText('Réglages');
		if (nom === 'Connexions') await expect(page.locator('.reglages')).toContainText('pas dans l\'exemple');
		await sansFauteGrave(page);
	}
	await page.goBack();
	await expect(colonne(page).locator('[aria-current="page"]')).toHaveText('IA');
	await page.goto('/#/reglages/nulle-part');
	await expect(colonne(page).locator('[aria-current="page"]')).toHaveText('Général');
	expect(erreurs).toEqual([]);
});

test('à 640 de large, un menu remplace la colonne', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 700 });
	await ouvrir(page, 'reglages/comptes');
	await expect(colonne(page)).toBeHidden();
	const menu = page.locator('.categories-menu').getByRole('button');
	await expect(menu).toContainText('Comptes');
	await menu.press('Enter');
	await expect(page.getByRole('menuitemradio')).toHaveText(NOMS);
	await page.getByRole('menuitemradio', { name: 'Dossiers' }).press('Enter');
	await expect(menu).toContainText('Dossiers');
	await capture(page, 'reglages-640-menu');
	await sansFauteGrave(page);
});

test('la taille du texte grandit, revient, et s’arrête où la fenêtre ne suit plus', async ({ page }) => {
	await ouvrir(page, 'reglages/apparence');
	const section = page.getByRole('region', { name: 'Taille du texte' });
	const vue = section.locator('output');
	await expect(vue).toContainText('100');
	await section.getByRole('button', { name: 'Plus grand' }).click();
	await expect(vue).toContainText('110');
	await expect.poll(() => page.evaluate(() => document.documentElement.style.getPropertyValue('--zoom'))).toBe('1.1');
	await capture(page, 'reglages-apparence');
	await section.getByRole('button', { name: 'Taille normale' }).click();
	await expect(vue).toContainText('100');
	await expect(section.getByRole('button', { name: 'Taille normale' })).toHaveCount(0);
	await page.setViewportSize({ width: 800, height: 700 });
	for (let fois = 0; fois < 9; fois++) await section.getByRole('button', { name: 'Plus grand' }).press('Enter');
	await expect(vue).toContainText('125');
	await expect(section).toContainText('élargis la fenêtre');
	await sansFauteGrave(page);
});
