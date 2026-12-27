// Changer la langue dans Réglages, avec le vrai moteur : la page se relit, et la langue se retrouve à la prochaine ouverture.
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const SUITE = [['Langue', 'English', 'en'], ['Language', 'Español', 'es'], ['Idioma', 'Italiano', 'it'], ['Lingua', 'Русский', 'ru'], ['Язык', '繁體中文', 'zh-Hant'], ['語言', 'Français', 'fr']] as const;

test("la langue se choisit dès l'écran de bienvenue, et le premier lancement continue dans cette langue", async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Bread/cut.mp4');
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	const titre = page.getByRole('heading', { level: 1 });
	await expect(titre).toHaveText('Bienvenue dans Régie');
	for (const [rang, [nom, voulue, code]] of SUITE.entries()) {
		const bouton = page.getByRole('banner').getByRole('button', { name: new RegExp(`^${nom}`) });
		if (rang % 2) await bouton.click();
		else { await bouton.focus(); await page.keyboard.press('Enter'); }
		if (code === 'en') { await expect(page.getByRole('menuitemradio')).toHaveCount(SUITE.length); await sansFauteGrave(page); await capture(page, 'bienvenue-menu'); }
		await page.getByRole('menuitemradio', { name: voulue, exact: true }).click();
		await expect(page.locator('html')).toHaveAttribute('lang', code);
		await expect(titre).toBeVisible();
		await capture(page, `bienvenue-${code}`);
	}
	await page.getByRole('banner').getByRole('button', { name: /^Langue/ }).click();
	await page.getByRole('menuitemradio', { name: 'English', exact: true }).click();
	await page.getByRole('button', { name: 'Choose my video folder', exact: true }).click();
	await expect(page.getByRole('banner').getByRole('button')).toHaveCount(0);
	await page.getByRole('button', { name: 'Continue', exact: true }).click();
	await page.getByRole('button', { name: 'Get started', exact: true }).click();
	await expect(page.locator('.ligne-video')).toHaveCount(1);
	// Les étapes portent la langue du moment où le dossier de Régie est créé.
	await page.goto(`${reel.adresse}/#/videos/toutes`);
	await expect(page.locator('.ligne-video')).toContainText('To sort');
	expect(erreurs).toEqual([]);
});

test('la langue se choisit dans Réglages, dans chacune des six', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await reel.lancer('Films');
	await reel.agir<'essayer_exemple'>({ type: 'essayer_exemple' });
	await page.goto(`${reel.adresse}/#/reglages`);
	for (const [rang, [titre, voulue, code]] of SUITE.entries()) {
		const section = page.getByRole('region', { name: titre, exact: true });
		await section.scrollIntoViewIfNeeded();
		const bouton = section.getByRole('button');
		if (rang % 2) await bouton.click();
		else { await bouton.focus(); await page.keyboard.press('Enter'); }
		const choix = page.getByRole('menuitemradio', { name: voulue, exact: true });
		await expect(choix).toBeVisible();
		await expect(page.getByRole('menuitemradio')).toHaveCount(SUITE.length);
		if (code === 'en') await capture(page, 'choisir-langue');
		await choix.click();
		await expect(page.locator('html')).toHaveAttribute('lang', code);
		await expect(page.getByRole('region', { name: SUITE[(rang + 1) % SUITE.length]?.[0] ?? '', exact: true })).toBeVisible();
		await page.reload();
		await expect(page.locator('html')).toHaveAttribute('lang', code);
		if (code === 'zh-Hant') { await page.getByRole('region', { name: '語言', exact: true }).scrollIntoViewIfNeeded(); await sansFauteGrave(page); await capture(page, 'choisir-langue-zh-Hant'); }
	}
	expect(erreurs).toEqual([]);
});
