// Amener un fichier ou un son des volets sur les pistes, à la souris ou d'un bouton, et ce que devient un fichier perdu.
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import { auTrait, montagePlein, ouvrirPlein, pose, pxParS } from './montagePlein.ts';
import { expect, test, type Locator, type Page } from './page.ts';
import { sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const ajouts = (demandes: Action[]) => demandes.filter((action) => action.type === 'ajouter_au_montage');
const vignette = (page: Page, nom: string) => page.getByRole('list', { name: 'Fichiers du montage' }).locator('.media', { hasText: nom });
const film = (page: Page) => page.locator('.piste.film .rail');

/** Prend `quoi` et l'amène à `t` secondes sur la piste vidéo, `dessous` pixels plus bas, sans lâcher. */
async function amener(page: Page, quoi: Locator, t: number, dessous = 0) {
	const s = await pxParS(page);
	const [depart, rail] = [(await quoi.boundingBox())!, (await film(page).boundingBox())!];
	await page.mouse.move(depart.x + depart.width / 2, depart.y + depart.height / 2);
	await page.mouse.down();
	await page.mouse.move(rail.x + t * s, rail.y + rail.height / 2 + dessous, { steps: 8 });
}

test('une vidéo amenée sur les pistes montre la coupe où elle se posera, et s’y pose', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { demandes } = await ouvrirPlein(page);
	await expect(pose(page, 'a')).toBeVisible();
	const s = await pxParS(page);
	await amener(page, vignette(page, 'semis.mp4'), 8);
	const coupe = page.locator('.coupe-visee');
	await expect(coupe).toBeVisible();
	const rail = (await film(page).boundingBox())!;
	const vise = (await coupe.boundingBox())!;
	expect(Math.abs(vise.x + vise.width / 2 - rail.x - 9 * s)).toBeLessThan(4);
	expect(ajouts(demandes)).toHaveLength(0);
	await page.mouse.up();
	await expect.poll(() => ajouts(demandes)).toHaveLength(1);
	expect(ajouts(demandes)[0]).toMatchObject({ a_s: 9, copier: false, remplace: null, ajouts: [{ type: 'fichier', source: 's', chemin: 'v1/semis.mp4' }] });
	await expect(coupe).toHaveCount(0);
	expect(erreurs).toEqual([]);
});

test('lâchée hors des pistes, elle ne s’ajoute pas ; Échap abandonne', async ({ page }) => {
	const { demandes } = await ouvrirPlein(page);
	await expect(pose(page, 'a')).toBeVisible();
	await amener(page, vignette(page, 'semis.mp4'), 8, -300);
	await page.mouse.up();
	await amener(page, vignette(page, 'semis.mp4'), 8);
	await page.keyboard.press('Escape');
	await page.mouse.up();
	await page.waitForTimeout(200);
	expect(ajouts(demandes)).toHaveLength(0);
	await expect(page.locator('.coupe-visee, .fantome')).toHaveCount(0);
});

test('un son du volet se pose sur une piste de sa sorte, ou en ouvre une quand elles sont prises', async ({ page }) => {
	const { demandes } = await ouvrirPlein(page);
	await expect(pose(page, 'a')).toBeVisible();
	await bouton(page, 'Sons').click();
	const son = page.getByRole('list', { name: 'Sons de la bibliothèque' }).getByRole('listitem').filter({ hasText: 'Matin au jardin' });
	await amener(page, son, 5, 60);
	await expect(page.locator('.a-poser-ici')).toBeVisible();
	await expect(page.getByText('Musique 2', { exact: true }), 'la musique prend déjà tout').toBeVisible();
	await page.mouse.up();
	await expect.poll(() => ajouts(demandes)).toHaveLength(1);
	expect(ajouts(demandes)[0]).toMatchObject({ ajouts: [{ type: 'element', element: 'matin' }] });
	expect((ajouts(demandes)[0] as { a_s: number }).a_s).toBeCloseTo(5, 0);
});

test('sans tirer : le bouton de la vignette et son menu posent au trait de lecture', async ({ page }) => {
	const { demandes } = await ouvrirPlein(page);
	await auTrait(page, 12);
	await vignette(page, 'compost.mp4').hover();
	await bouton(page, 'Poser « compost.mp4 » au trait de lecture').click();
	await expect.poll(() => ajouts(demandes)).toHaveLength(1);
	await vignette(page, 'recolte.jpg').click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Poser au trait de lecture' }).click();
	await expect.poll(() => ajouts(demandes)).toHaveLength(2);
	const [premier, second] = ajouts(demandes).map((ajout) => (ajout as { a_s: number }).a_s);
	expect(premier).toBeCloseTo(12, 1);
	// La photo se met après la vidéo, qui n'est pas encore arrivée.
	expect(second).toBeGreaterThan(premier);
});

test('la recherche des fichiers prend le texte et se laisse sélectionner', async ({ page }) => {
	await ouvrirPlein(page);
	const champ = page.getByRole('searchbox', { name: 'Rechercher' }).or(page.getByPlaceholder('Rechercher')).first();
	await champ.fill('compost');
	await expect(page.getByRole('list', { name: 'Fichiers du montage' }).locator('.media')).toHaveCount(1);
	await champ.dblclick();
	expect(await champ.evaluate((un) => (un as HTMLInputElement).selectionEnd! - (un as HTMLInputElement).selectionStart!)).toBe(7);
});

test('un fichier perdu : son plan le dit, propose de le retrouver, et le reste se monte', async ({ page }) => {
	const vivant = await ouvrirPlein(page, montagePlein({ perdu: 'arrosage' }));
	await expect(page.locator('.morceau.plan[data-absent]')).toHaveCount(1);
	await expect(pose(page, 'b')).toHaveAccessibleName(/introuvable/);
	await expect(page.locator('.morceau.plan').getByRole('button', { name: 'Retrouver le fichier' })).toBeVisible();
	await pose(page, 'b').click({ button: 'right' });
	await expect(page.getByRole('menuitem', { name: 'Retrouver le fichier' })).toBeVisible();
	await page.keyboard.press('Escape');
	await sansFauteGrave(page);
	await auTrait(page, 12);
	await page.getByRole('toolbar').getByRole('button', { name: 'Couper ici' }).click();
	await expect.poll(() => vivant.etat.vu.montage.plans.length).toBe(7);
	await page.getByRole('button', { name: 'Lire', exact: true }).click();
	await expect.poll(async () => Number(await page.getByRole('slider', { name: 'Instant de la vidéo' }).getAttribute('aria-valuenow'))).toBeGreaterThan(12);
});
