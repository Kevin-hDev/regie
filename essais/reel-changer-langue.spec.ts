// Changer la langue dans Réglages, avec le vrai moteur : la page se relit, et la langue se retrouve à la prochaine ouverture.
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const SUITE = [['Langue', 'English', 'en'], ['Language', 'Español', 'es'], ['Idioma', 'Italiano', 'it'], ['Lingua', 'Русский', 'ru'], ['Язык', '繁體中文', 'zh-Hant'], ['語言', 'Français', 'fr']] as const;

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
