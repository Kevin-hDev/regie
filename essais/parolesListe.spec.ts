// La liste des paroles : aller à un mot, suivre la vidéo, le clavier, et des milliers de mots. Avec un banc joué.
import { expect, test, type Page } from '@playwright/test';
import { ecoute, ecoutee, lignes, longues, mot, phrase, volet } from './parolesDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer, lecture } from './videoDonnees.ts';

const dit = (page: Page) => page.locator('.mot[aria-current]');
const defile = (page: Page) => page.locator('.volet').evaluate((zone) => zone.scrollTop);
const lire = async (page: Page) => { await page.keyboard.press('Space'); await expect.poll(async () => (await lecture(page)).arretee).toBe(false); };
const actif = (page: Page) => page.evaluate(() => document.activeElement?.getAttribute('aria-label') ?? document.activeElement?.textContent);
/** Trois par seconde : la liste défile plusieurs fois pendant les douze secondes de la vidéo. */
const SUIVIES = { paroles: { ecoute: ecoute(longues(36, 1 / 3)) } };

test('un clic sur un mot y amène la vidéo, et le mot dit se voit autrement que par la couleur', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ecoutee(page);
	await jouer(page);
	await expect(dit(page)).toHaveCount(0);
	await mot(page, 'saladier.').click();
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(3 + (12 * 2.5) / 13, 1);
	await expect(dit(page)).toHaveText('saladier.');
	await expect(dit(page)).toHaveCSS('text-decoration-line', 'underline');
	expect((await lecture(page)).arretee).toBe(true);
	await capture(page, 'paroles-mot-dit');
	await sansFauteGrave(page);
	// Entre deux phrases, plus rien n'est marqué.
	await page.evaluate(() => { document.querySelector('video')!.currentTime = 5.7; });
	await expect(dit(page)).toHaveCount(0);
	// Pendant la lecture, la marque avance d'elle-même. Relevé dans la page : un regard de temps en temps manquerait des mots.
	const marques = await page.evaluateHandle(() => {
		const vues = new Set<string>();
		new MutationObserver(() => vues.add(document.querySelector('.mot[aria-current]')?.textContent ?? '')).observe(document.querySelector('.paroles')!, { subtree: true, attributeFilter: ['aria-current'] });
		return vues;
	});
	await page.keyboard.press('Space');
	await expect.poll(() => marques.evaluate((vues) => vues.size)).toBeGreaterThan(2);
	await mot(page, 'pain,').click();
	expect((await lecture(page)).arretee).toBe(false);
	await expect.poll(async () => (await lecture(page)).instant).toBeLessThan(3);
	expect(erreurs).toEqual([]);
});

test('la liste suit la lecture tant qu’on la regarde', async ({ page }) => {
	await ecoutee(page, SUIVIES);
	await jouer(page);
	await mot(page, 'Phrase').first().click();
	await lire(page);
	await expect.poll(() => defile(page), { timeout: 15_000 }).toBeGreaterThan(400);
	await expect(dit(page)).toBeInViewport();
	await expect(bouton(page, 'Voir ce qui se dit')).toHaveCount(0);
});

test('elle ne bouge pas sous quelqu’un qui lit ailleurs, et un bouton ramène à ce qui se dit', async ({ page }) => {
	await ecoutee(page, { paroles: { ecoute: ecoute(longues(300, 0.1)) } });
	await jouer(page);
	await lire(page);
	await page.locator('.volet').evaluate((zone) => { zone.scrollTop = 9000; });
	const retour = bouton(page, 'Voir ce qui se dit');
	await expect(retour).toBeVisible();
	const la = await defile(page);
	const avant = (await lecture(page)).instant;
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(avant + 1);
	expect(await defile(page)).toBe(la);
	await capture(page, 'paroles-lit-ailleurs');
	await sansFauteGrave(page);
	await retour.click();
	await expect(dit(page)).toBeInViewport();
	await expect(retour).toHaveCount(0);
	// Revenue à ce qui se dit, elle le suit à nouveau.
	const revenu = await defile(page);
	await expect.poll(() => defile(page)).toBeGreaterThan(revenu + 100);
});

test('elle ne bouge pas sous le clavier, ni pendant qu’on écrit ailleurs', async ({ page }) => {
	await ecoutee(page, SUIVIES);
	await jouer(page);
	await bouton(page, 'Réécouter').focus();
	await page.keyboard.press('Tab');
	expect(await actif(page)).toBe('Phrase');
	await lire(page);
	await expect.poll(async () => (await lecture(page)).instant, { timeout: 12_000 }).toBeGreaterThan(6);
	expect(await defile(page)).toBe(0);
	await expect(lignes(page).first().locator('.mot').first()).toBeFocused();
});

test('au clavier : Tab s’arrête une fois, les flèches vont de mot en mot et de phrase en phrase', async ({ page }) => {
	await ecoutee(page);
	await jouer(page);
	await bouton(page, 'Réécouter').focus();
	await page.keyboard.press('Tab');
	const suite: [touche: string, attendu: string][] = [
		['ArrowRight', 'pain,'], ['ArrowLeft', 'Ce'], ['ArrowLeft', 'Ce'], ['End', 'Corriger la phrase de 0:00'], ['ArrowRight', 'On'], ['ArrowLeft', 'Corriger la phrase de 0:00'],
		['ArrowDown', 'Corriger la phrase de 0:03'], ['Home', 'On'], ['ArrowRight', 'mélange'], ['ArrowDown', 'on'], ['ArrowUp', 'mélange'], ['ArrowUp', 'pain,'], ['ArrowUp', 'pain,'],
	];
	expect(await actif(page)).toBe('Ce');
	for (const [touche, attendu] of suite) {
		await page.keyboard.press(touche);
		await expect.poll(() => actif(page), `après ${touche}`).toBe(attendu);
	}
	expect((await lecture(page)).instant).toBe(0);
	// Une phrase plus courte : le dernier mot, pas le bouton pour corriger.
	await page.keyboard.press('Home');
	await page.keyboard.press('ArrowDown');
	for (let pas = 0; pas < 12; pas += 1) await page.keyboard.press('ArrowRight');
	await expect.poll(() => actif(page)).toBe('saladier.');
	await page.keyboard.press('ArrowUp');
	await expect.poll(() => actif(page)).toBe('jamais.');
	await page.keyboard.press('Enter');
	await expect(dit(page)).toHaveText('jamais.');
	await page.keyboard.press('Tab');
	expect(await page.locator('.paroles').evaluate((liste) => liste.contains(document.activeElement))).toBe(false);
	await page.keyboard.press('Shift+Tab');
	expect(await actif(page)).toBe('jamais.');
	// Les autres touches du lecteur marchent encore ici.
	await page.keyboard.press('Space');
	await expect.poll(async () => (await lecture(page)).arretee).toBe(false);
});

test('vingt minutes de paroles : peu de lignes dans la page, et les flèches traversent la liste', async ({ page }) => {
	await ecoutee(page, { paroles: { ecoute: ecoute(longues(600, 2)) } });
	await expect(lignes(page).first()).toBeVisible();
	expect(await page.locator('.mot').count()).toBeLessThan(700);
	await expect(lignes(page).first()).toHaveAttribute('aria-setsize', '600');
	await bouton(page, 'Réécouter').focus();
	await page.keyboard.press('Tab');
	for (let pas = 1; pas <= 60; pas += 1) {
		await page.keyboard.press('ArrowDown');
		await expect(page.locator(`li[data-index="${pas}"] .mot`).first()).toBeFocused();
	}
	await expect(page.locator('li[data-index="60"]')).toBeInViewport({ ratio: 1 });
	// Aucune ligne n'en recouvre une autre, malgré leurs hauteurs.
	const cadres = await lignes(page).evaluateAll((toutes) => toutes.map((une) => une.getBoundingClientRect()).map(({ top, bottom }) => [top, bottom]));
	for (const [rang, [haut]] of cadres.entries()) if (rang > 0) expect(haut).toBeGreaterThanOrEqual(cadres[rang - 1][1] - 0.5);
	await capture(page, 'paroles-vingt-minutes');
	// La ligne qui a le clavier reste dans la page, même loin de ce qui se voit.
	await page.locator('.volet').evaluate((zone) => { zone.scrollTop = 0; });
	await expect(page.locator('li[data-index="60"] .mot').first()).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await expect(page.locator('li[data-index="61"]')).toBeInViewport();
});

test('arrivée de la recherche : la vidéo et la liste sont à cet instant', async ({ page }) => {
	await ecoutee(page, { ...SUIVIES, adresse: 'video/v1?onglet=paroles&instant=10' });
	await jouer(page);
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(10, 1);
	await expect(dit(page)).toHaveText('Phrase');
	await expect(page.locator('li[data-index="30"]')).toBeInViewport({ ratio: 1 });
	await expect(page.locator('li[data-index="30"]').locator('.mot[aria-current]')).toHaveCount(1);
	await expect(page).toHaveURL(/onglet=paroles$/);
});

test('sans vidéo lisible : le texte sans boutons de mots, à l’endroit demandé, et corrigeable', async ({ page }) => {
	await ecoutee(page, { ...SUIVIES, forme: 'illisible', adresse: 'video/v1?onglet=paroles&instant=10' });
	await expect(page.locator('li[data-index="30"]')).toBeInViewport({ ratio: 1 });
	await expect(page.locator('.mot')).toHaveCount(0);
	await bouton(page, 'Réécouter').focus();
	await page.keyboard.press('Tab');
	expect(await actif(page)).toMatch(/^Corriger la phrase de 0:/);
	await sansFauteGrave(page);
});

test('à 640 pixels, un mot sans fin et de l’arabe restent dans le volet', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 700 });
	await ecoutee(page, { paroles: { ecoute: ecoute([phrase('a', 0, 2, `Hiiii${'i'.repeat(200)} fin.`), phrase('b', 2, 4, 'هذا الخبز بلا عجن.')], { langue: null }) } });
	await expect(volet(page)).toContainText('Écoutées le 4 mars');
	expect(await page.locator('.volet').evaluate((zone) => zone.scrollWidth - zone.clientWidth)).toBeLessThanOrEqual(0);
	await expect(lignes(page).nth(1).locator('p')).toHaveCSS('direction', 'rtl');
	await capture(page, 'paroles-640');
	await sansFauteGrave(page);
});
