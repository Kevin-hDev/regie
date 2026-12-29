// Cadrer en tirant sur l'image, recadrer ses bords, et le volet de réglages quand la place manque.
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import { tirer } from './montageDonnees.ts';
import { auTrait, ouvrirPlein, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, suivreErreurs } from './regard.ts';

const volet = (page: Page) => page.getByRole('region', { name: 'Réglages', exact: true });
const cadre = (page: Page) => page.locator('.cadre-plan');
const image = (page: Page) => page.locator('.lecteur canvas');
const annuler = (page: Page) => page.getByRole('toolbar').getByRole('button', { name: 'Annuler', exact: true });
const cadrage = ({ plans }: Montage, id = 'b') => plans.find((un) => un.id === id)!.cadrage;
const arrondi = (valeur: number) => Math.round(valeur * 100) / 100;

/** Le plan « b » choisi, et le trait dessus. */
async function ouvrirSurB(page: Page) {
	const vivant = await ouvrirPlein(page);
	await expect(pose(page, 'b')).toBeVisible();
	await auTrait(page, 6);
	await pose(page, 'b').click();
	await expect(cadre(page)).toHaveAttribute('data-pris', 'true');
	return vivant;
}

test('un clic sur l’image choisit le plan qu’on voit, sans rien changer', async ({ page }) => {
	const { gestes } = await ouvrirPlein(page);
	await expect(pose(page, 'b')).toBeVisible();
	await auTrait(page, 6);
	await expect(cadre(page).locator('i')).toHaveCount(0);
	await cadre(page).click();
	await expect(pose(page, 'b')).toHaveAttribute('aria-pressed', 'true');
	await expect(cadre(page).locator('i')).toHaveCount(4);
	await auTrait(page, 11);
	await expect(cadre(page).locator('i'), 'le plan choisi n’est plus celui qu’on voit').toHaveCount(0);
	expect(gestes).toHaveLength(0);
});

test('tirer l’image déplace le plan : une étape, montrée pendant le geste, et Annuler la remet', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { gestes, etat } = await ouvrirSurB(page);
	const { width, height } = (await image(page).boundingBox())!;
	await tirer(page, cadre(page), width * 0.3, height * 0.2, { tenir: true });
	const gauche = async () => Number.parseFloat((await cadre(page).locator('i').first().getAttribute('style'))!.split('left:')[1]);
	expect(await gauche()).toBeGreaterThan(25);
	expect(gestes).toHaveLength(0);
	await capture(page, 'editeur-cadrage-geste');
	await page.mouse.up();
	await expect.poll(() => gestes.map(({ geste }) => geste)).toEqual(['cadrer']);
	expect(arrondi(cadrage(etat.vu.montage).x)).toBeCloseTo(0.3, 1);
	expect(arrondi(cadrage(etat.vu.montage).y)).toBeCloseTo(0.2, 1);
	await annuler(page).click();
	await expect.poll(() => cadrage(etat.vu.montage)).toMatchObject({ x: 0, y: 0 });
	await expect.poll(gauche, { message: 'l’écran l’a remis aussi' }).toBe(0);
	await tirer(page, cadre(page), 5, height * 0.2);
	await expect.poll(() => cadrage(etat.vu.montage).y).toBeGreaterThan(0.1);
	expect(cadrage(etat.vu.montage).x, 'à cinq pixels du centre, il s’y colle').toBe(0);
	expect(erreurs).toEqual([]);
});

test('tirer un coin agrandit autour du centre, et rien d’autre', async ({ page }) => {
	const { gestes, etat } = await ouvrirSurB(page);
	const { width, height } = (await image(page).boundingBox())!;
	const coin = cadre(page).locator('i').nth(0);
	await tirer(page, coin, width * 0.25, height * 0.25);
	await expect.poll(() => gestes.length).toBe(1);
	expect(cadrage(etat.vu.montage).zoom).toBeCloseTo(0.5, 1);
	expect({ ...cadrage(etat.vu.montage), zoom: 1 }).toEqual({ mode: 'remplir', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir: false, coupe: { gauche: 0, haut: 0, droite: 0, bas: 0 } });
});

test('une IA change le plan pendant qu’on tire l’image : les deux restent ; s’il part, rien ne se passe', async ({ page }) => {
	const vivant = await ouvrirSurB(page);
	const { height } = (await image(page).boundingBox())!;
	const change = (montage: Montage): Montage => ({ ...montage, plans: montage.plans.map((un) => (un.id === 'b' ? { ...un, volume: -9, cadrage: { ...un.cadrage, rotation: 90 } } : un)) });
	await tirer(page, cadre(page), 0, height * 0.2, { tenir: true });
	await vivant.ailleurs(change);
	await expect.poll(() => vivant.etat.lectures).toBeGreaterThan(1);
	await page.mouse.up();
	await expect.poll(() => vivant.gestes.length).toBe(1);
	expect(vivant.etat.vu.montage.plans[1]).toMatchObject({ volume: -9, cadrage: { rotation: 90 } });
	expect(cadrage(vivant.etat.vu.montage).y).toBeGreaterThan(0.1);
	await tirer(page, cadre(page), 0, height * -0.3, { tenir: true });
	const lectures = vivant.etat.lectures;
	await vivant.ailleurs((montage) => ({ ...montage, plans: montage.plans.filter(({ id }) => id !== 'b') }));
	await expect.poll(() => vivant.etat.lectures).toBeGreaterThan(lectures);
	await page.mouse.up();
	await expect(pose(page, 'b')).toHaveCount(0);
	await expect(page.getByRole('alert')).toHaveCount(0);
	expect(vivant.gestes).toHaveLength(1);
});

test('« Recadrer » : l’image en entier, un bord tiré l’enlève, même retournée ; un autre choix en sort', async ({ page }) => {
	const { gestes, etat } = await ouvrirSurB(page);
	const recadrer = volet(page).getByRole('button', { name: 'Recadrer' });
	await volet(page).getByRole('button', { name: 'Retourner' }).click();
	await recadrer.click();
	await expect(recadrer).toHaveAttribute('aria-pressed', 'true');
	await expect(cadre(page)).toHaveCount(0);
	const { width } = (await page.locator('.recadrer').boundingBox())!;
	await tirer(page, page.locator('.recadrer [data-bord="gauche"]'), width * 0.25);
	await expect.poll(() => gestes.length).toBe(2);
	const { coupe } = cadrage(etat.vu.montage);
	expect(coupe.droite, 'retournée, sa gauche est la droite du fichier').toBeCloseTo(0.25, 1);
	expect({ ...coupe, droite: 0 }).toEqual({ gauche: 0, haut: 0, droite: 0, bas: 0 });
	await volet(page).getByRole('slider', { name: 'Bord du bas', exact: true }).fill('0.4');
	await expect.poll(() => cadrage(etat.vu.montage).coupe.bas).toBe(0.4);
	await capture(page, 'editeur-cadrage-recadrer');
	await pose(page, 'sm').click();
	await expect(page.locator('.recadrer')).toHaveCount(0);
	await pose(page, 'b').click();
	await expect(recadrer).toHaveAttribute('aria-pressed', 'false');
	await expect(cadre(page)).toHaveAttribute('data-pris', 'true');
});

test('choisir, ne plus choisir, recadrer : l’image garde sa place', async ({ page }) => {
	await ouvrirPlein(page);
	await expect(pose(page, 'b')).toBeVisible();
	for (const [width, height] of [[1280, 800], [900, 700], [640, 480]]) {
		await page.setViewportSize({ width, height });
		await auTrait(page, 6);
		const depart = await image(page).boundingBox();
		await pose(page, 'b').click();
		await expect(volet(page)).toBeVisible();
		expect(await image(page).boundingBox(), `choisi, à ${width}`).toEqual(depart);
		await volet(page).getByRole('button', { name: 'Recadrer' }).click();
		expect(await image(page).boundingBox(), `recadré, à ${width}`).toEqual(depart);
		await page.keyboard.press('Escape');
		await expect(page.locator('.recadrer')).toHaveCount(0);
		await page.keyboard.press('Escape');
		await expect(pose(page, 'b')).toHaveAttribute('aria-pressed', 'false');
		expect(await image(page).boundingBox(), `plus choisi, à ${width}`).toEqual(depart);
	}
});

test('sans la place : les réglages viennent au choix, s’en vont avec lui, et s’appellent par leur nom', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 480 });
	await ouvrirPlein(page);
	const rail = (nom: string) => page.locator('.rail-ajouts').getByRole('button', { name: nom, exact: true });
	const medias = page.locator('.grille-medias');
	await expect(medias).toBeVisible();
	await expect(volet(page)).toBeHidden();
	await pose(page, 'b').click();
	await expect(volet(page)).toBeVisible();
	await expect(medias).toBeHidden();
	await expect(rail('Réglages')).toHaveAttribute('aria-current', 'true');
	const { width } = (await page.locator('main.montage').boundingBox())!;
	expect(await page.locator('main.montage').evaluate((ecran) => ecran.scrollWidth), 'rien ne dépasse').toBeLessThanOrEqual(width);
	await rail('Médias').click();
	await expect(medias).toBeVisible();
	await expect(pose(page, 'b'), 'il reste choisi').toHaveAttribute('aria-pressed', 'true');
	await rail('Réglages').click();
	await volet(page).getByRole('slider', { name: 'Zoom', exact: true }).focus();
	await page.keyboard.press('Escape');
	await expect(medias).toBeVisible();
	await expect.poll(() => page.evaluate(() => document.activeElement?.getClientRects().length ?? 0), { message: 'le clavier n’est pas dans un volet caché' }).toBeGreaterThan(0);
	await expect.poll(() => page.evaluate(() => document.activeElement !== document.body)).toBe(true);
});

test('cadrer sans la souris : un curseur envoie une fois, Espace pilote la vidéo, Échap sort de « Recadrer » puis du choix', async ({ page }) => {
	const { gestes, etat } = await ouvrirSurB(page);
	const curseur = (nom: string) => volet(page).getByRole('slider', { name: nom, exact: true });
	await curseur('Gauche-droite').focus();
	for (let fois = 0; fois < 5; fois += 1) await page.keyboard.press('ArrowRight');
	await page.keyboard.press('Tab');
	await expect.poll(() => cadrage(etat.vu.montage).x).toBeCloseTo(0.05, 2);
	expect(gestes.length, 'une étape par touche au plus').toBeLessThanOrEqual(5);
	await expect(curseur('Haut-bas')).toBeFocused();
	await page.keyboard.press('Space');
	await expect(page.getByRole('button', { name: 'Pause', exact: true })).toBeVisible();
	await expect(cadre(page).locator('i'), 'pas de poignées sur une image qui bouge').toHaveCount(0);
	await page.keyboard.press('Space');
	await expect(cadre(page).locator('i')).toHaveCount(4);

	await volet(page).getByRole('button', { name: 'Recadrer' }).focus();
	await page.keyboard.press('Enter');
	await expect(page.locator('.recadrer')).toBeVisible();
	await curseur('Bord gauche').focus();
	await page.keyboard.press('ArrowRight');
	await page.keyboard.press('Escape');
	await expect(page.locator('.recadrer')).toHaveCount(0);
	await expect.poll(() => page.evaluate(() => document.activeElement !== document.body), { message: 'le curseur est parti, le clavier reste dans le volet' }).toBe(true);
	await expect(pose(page, 'b')).toHaveAttribute('aria-pressed', 'true');
	await page.keyboard.press('Escape');
	await expect(pose(page, 'b')).toHaveAttribute('aria-pressed', 'false');
	await expect.poll(() => page.evaluate(() => document.activeElement !== document.body)).toBe(true);
});
