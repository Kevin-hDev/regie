// Changer la langue relit la page : jamais pour rien, et jamais au prix d'un texte en cours. Banc joué.
import { expect, test, type Page } from './page.ts';
import type { LangueAppli } from '../ecrans/plateforme/contrat/LangueAppli.ts';
import { banc, detail, retour } from './videoDonnees.ts';

/** Perdu quand la page se relit. */
const marquer = (page: Page) => page.evaluate(() => { (window as unknown as { la?: boolean }).la = true; });
const relue = (page: Page) => page.evaluate(() => (window as unknown as { la?: boolean }).la !== true);

test('la même langue annoncée ne relit rien ; une autre attend la fin du texte', async ({ page }) => {
	const etat: { langue: LangueAppli } = { langue: 'fr' };
	const joue = await banc(page, { video: detail('vertical', { retours: [retour('r1', 1, 'Couper le début')] }), langue: () => etat.langue });
	await page.goto('/#/video/v1?onglet=retours');
	await page.getByRole('button', { name: 'Actions sur ce retour' }).first().click();
	await page.getByRole('menuitem', { name: 'Fait, avec une réponse…' }).click();
	const reponse = page.getByRole('textbox', { name: 'Réponse' });
	await reponse.fill('Le début est coupé');
	await marquer(page);
	await joue.annoncer({ type: 'langue' });
	etat.langue = 'en';
	await joue.annoncer({ type: 'langue' });
	await page.waitForTimeout(1_500);
	expect(await relue(page)).toBe(false);
	await expect(reponse).toHaveValue('Le début est coupé');
	await reponse.fill('');
	await expect.poll(() => relue(page).catch(() => false)).toBe(true);
	await expect(page.locator('html')).toHaveAttribute('lang', 'en');
});

test('sans texte en cours : la même langue ne relit rien, une autre relit tout de suite', async ({ page }) => {
	const etat: { langue: LangueAppli } = { langue: 'fr' };
	const joue = await banc(page, { idees: [], langue: () => etat.langue });
	await page.goto('/#/idees');
	await marquer(page);
	await joue.annoncer({ type: 'langue' });
	await page.waitForTimeout(300);
	expect(await relue(page)).toBe(false);
	etat.langue = 'es';
	await joue.annoncer({ type: 'langue' });
	await expect.poll(() => relue(page).catch(() => false)).toBe(true);
	await expect(page.locator('html')).toHaveAttribute('lang', 'es');
});
