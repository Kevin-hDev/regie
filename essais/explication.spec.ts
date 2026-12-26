// L'explication d'une page : ouverte tant qu'on ne l'a pas fermée, rouverte par « ? », au clavier comme à la souris.
import { expect, test, type Page } from '@playwright/test';
import { EXPLICATIONS, EXPLIQUER, FERMER } from '../ecrans/textes/explications.ts';
import { fr } from '../ecrans/textes/francais.ts';
import { banc } from './ideesDonnees.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';

// Un navigateur neuf : aucune page n'a encore été lue.
test.use({ storageState: { cookies: [], origins: [] } });

const bande = (page: Page) => page.getByRole('region', { name: EXPLIQUER, exact: true });
const aide = (page: Page) => page.getByRole('button', { name: EXPLIQUER, exact: true });

test('fermée par la croix, elle le reste pour cette page seulement, et « ? » la rouvre', async ({ page }) => {
	await banc(page, { adresse: 'chiffres' });
	await expect(bande(page)).toContainText(fr(EXPLICATIONS.chiffres!.sert));
	await page.getByRole('button', { name: fr(FERMER) }).click();
	await expect(bande(page)).toHaveCount(0);
	await expect(aide(page)).toBeFocused();
	await expect(aide(page)).toHaveAttribute('aria-expanded', 'false');

	await page.reload();
	await expect(aide(page)).toBeVisible();
	await expect(bande(page)).toHaveCount(0);

	await page.goto('/#/idees');
	await expect(bande(page)).toContainText(fr(EXPLICATIONS.idees!.sert));

	await page.goto('/#/chiffres');
	await expect(aide(page)).toHaveAttribute('aria-expanded', 'false');
	await aide(page).click();
	await expect(bande(page)).toContainText(fr(EXPLICATIONS.chiffres!.faire));
	await aide(page).click();
	await expect(bande(page)).toHaveCount(0);
});

test("deux pages servies par le même écran n'échangent pas leur explication", async ({ page }) => {
	await banc(page, { adresse: 'videos/finir' });
	await page.getByRole('button', { name: fr(FERMER) }).click();
	await expect(bande(page)).toHaveCount(0);
	await page.getByRole('navigation').getByRole('link', { name: 'Toutes' }).click();
	await expect(bande(page)).toContainText(fr(EXPLICATIONS['videos/toutes']!.sert));
	await page.getByRole('navigation').getByRole('link', { name: 'À finir' }).click();
	await expect(aide(page)).toHaveAttribute('aria-expanded', 'false');
});

test('au clavier : « ? » ouvre, la croix ferme et rend sa place', async ({ page }) => {
	await banc(page, { adresse: 'idees' });
	await auClavier(page, fr(FERMER));
	await expect(bande(page)).toHaveCount(0);
	await expect(aide(page)).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(bande(page)).toBeVisible();
});

test("une page sans explication n'a pas de « ? »", async ({ page }) => {
	for (const adresse of ['recherche', 'constructor']) {
		await banc(page, { adresse });
		await expect(page.locator('header.outils')).toBeVisible();
		await expect(aide(page)).toHaveCount(0);
	}
});

test('dans une petite fenêtre, la page garde sa place et la bande défile', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await page.setViewportSize({ width: 640, height: 480 });
	await banc(page, { adresse: 'accueil' });
	await expect(bande(page)).toBeVisible();
	const [haut, contenu] = [await bande(page).boundingBox(), await page.getByRole('main').boundingBox()];
	expect(haut!.height).toBeLessThan(480 * .46);
	expect(contenu!.height).toBeGreaterThan(150);
	await capture(page, 'explication-petite');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});
