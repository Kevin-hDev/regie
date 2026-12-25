// Les onglets d'une vidéo : lisibles à toutes les largeurs du volet, au clavier, et sous leurs anciennes adresses.
import { expect, test, type Page } from '@playwright/test';
import { montage } from './montageDonnees.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { bouton, jouer, retour } from './videoDonnees.ts';

const onglet = (page: Page, nom: string) => page.getByRole('tab', { name: nom });
const RETOURS = Array.from({ length: 12 }, (_, rang) => retour(`r${rang}`, rang, `Retour ${rang}`));

test('à 260, 300 et 520 pixels, aucun nom d’onglet n’est coupé', async ({ page }) => {
	await montage(page, { regler: (etat) => { etat.fiche.retours = RETOURS; etat.vue.retours_ouverts = RETOURS.length; } });
	await jouer(page);
	const poignee = page.getByRole('separator', { name: 'Largeur du volet de droite' });
	for (const [touches, largeur] of [[['Home'], 260], [Array(4).fill('ArrowLeft'), 300], [['Enter'], 304], [['End'], 520]] as const) {
		await poignee.focus();
		for (const touche of touches) await page.keyboard.press(touche);
		await expect.poll(async () => Math.round((await page.locator('.inspecteur').boundingBox())!.width)).toBe(largeur);
		const coupes = await page.locator('.onglets [role="tab"] span').evaluateAll((noms) => noms.filter((nom) => nom.scrollWidth > nom.clientWidth + 1 && getComputedStyle(nom).display !== 'inline').map((nom) => `${nom.textContent} ${nom.scrollWidth} > ${nom.clientWidth}`));
		expect(coupes, `${largeur} px`).toEqual([]);
		const barre = (await page.locator('.inspecteur').boundingBox())!;
		for (const bouton of await page.locator('.onglets > .bouton-menu, .onglets [role="tab"]').all()) {
			const { x, width } = (await bouton.boundingBox())!;
			expect(x, `${largeur} px`).toBeGreaterThanOrEqual(barre.x);
			expect(x + width, `${largeur} px`).toBeLessThanOrEqual(barre.x + barre.width);
		}
		await capture(page, `onglets-${largeur}`);
	}
	await sansFauteGrave(page);
});

test('au clavier : les flèches passent d’un volet à l’autre, le menu ouvre les autres', async ({ page }) => {
	await montage(page);
	await onglet(page, 'Musique').focus();
	for (const nom of ['Couverture', 'Retours', 'Légende', 'Musique']) {
		await page.keyboard.press('ArrowRight');
		await expect(onglet(page, nom)).toBeFocused();
		await expect(onglet(page, nom)).toHaveAttribute('aria-selected', 'true');
		await expect(page.getByRole('tabpanel', { name: nom })).toBeVisible();
	}
	await expect(page.locator('.onglets').getByRole('heading')).toHaveCount(0);
	await page.keyboard.press('Tab');
	await expect(bouton(page, 'Autres volets')).toBeFocused();
	await page.keyboard.press('Enter');
	await page.getByRole('menuitemradio', { name: 'Fichiers' }).press('Enter');
	await expect(page.getByRole('tabpanel', { name: 'Fichiers' })).toBeVisible();
	await expect(page).toHaveURL(/onglet=fichiers$/);
	await expect(page.locator('.onglets [role="tab"][aria-selected="true"]')).toHaveCount(0);
	// Aucun des quatre noms n'est choisi : celui du volet ouvert s'écrit dessous.
	await expect(page.locator('.onglets').getByRole('heading', { name: 'Fichiers' })).toBeVisible();
	await capture(page, 'onglets-au-menu');
	// Sans onglet choisi, le clavier entre encore dans la barre.
	await bouton(page, 'Autres volets : Fichiers').focus();
	await page.keyboard.press('Shift+Tab');
	await expect(onglet(page, 'Musique')).toBeFocused();
});

test('les anciennes adresses ouvrent leur volet ; sans onglet, celui où il reste à faire', async ({ page }) => {
	const { etat } = await montage(page, { regler: (vu) => { vu.fiche.retours = RETOURS; } });
	for (const [adresse, nom] of [['retours', 'Retours'], ['paroles', 'Paroles'], ['script', 'Script'], ['fichiers', 'Fichiers']]) {
		await page.goto(`/#/video/v1?onglet=${adresse}`);
		await expect(page.getByRole('tabpanel', { name: nom })).toBeVisible();
	}
	const neuve = async (adresse: string) => { await page.goto('about:blank'); await page.goto(adresse); };
	await neuve('/#/video/v1?onglet=retours&retour=r5');
	await expect(page.locator('.volet-retours li[data-montre]')).toContainText('Retour 5');
	await neuve('/#/video/v1');
	await expect(page.getByRole('tabpanel', { name: 'Couverture' })).toBeVisible();
	await neuve('/#/video/v1?onglet=inconnu');
	await expect(page.getByRole('tabpanel', { name: 'Couverture' })).toBeVisible();
	etat.vue.manque = [];
	await neuve('/#/video/v1');
	await expect(page.getByRole('tabpanel', { name: 'Retours' })).toBeVisible();
});
