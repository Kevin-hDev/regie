// Les gestes sur les pistes d'un montage, à la souris : chacun part une seule fois, et l'écran montre ce que dit le moteur.
import type { ChangementMontage } from '../ecrans/plateforme/contrat/ChangementMontage.ts';
import { retenir } from './bancJoue.ts';
import { tirer } from './montageDonnees.ts';
import { auTrait, bout, montagePlein, ouvrirPlein, pose, pxParS, suite } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { sansFauteGrave, suivreErreurs } from './regard.ts';

const outil = (page: Page, nom: string | RegExp) => page.getByRole('toolbar').getByRole('button', { name: nom });
const choisis = (page: Page) => page.locator('[data-partie][aria-pressed=true]');
const quoi = (changements: ChangementMontage[]) => changements.map((un) => un.quoi);
const DEPART = ['a 4', 'b 5', 'c 6', 'd 3', 'e 4', 'f 2'];

test('un clic choisit et n’envoie rien ; un clic dans le vide ne choisit plus rien', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { gestes } = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await expect(choisis(page)).toHaveAttribute('data-partie', 'b');
	await pose(page, 'sv2').click();
	await expect(choisis(page)).toHaveAttribute('data-partie', 'sv2');
	const s = await pxParS(page);
	await page.locator('.piste.voix .rail').first().click({ position: { x: 6.5 * s, y: 12 } });
	await expect(choisis(page)).toHaveCount(0);
	await sansFauteGrave(page);
	expect(gestes).toHaveLength(0);
	expect(erreurs).toEqual([]);
});

test('couper ici coupe le plan sous le trait et choisit le morceau de droite', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await auTrait(page, 6);
	await outil(page, 'Couper ici').click();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 2', 'neuf 3', 'c 6', 'd 3', 'e 4', 'f 2']);
	expect(vivant.gestes).toHaveLength(1);
	expect(vivant.gestes[0]).toMatchObject({ geste: 'couper', revision: 3, changements: [{ quoi: 'couper_plan', id: 'b' }] });
	await expect(choisis(page)).toHaveAttribute('data-partie', vivant.etat.vu.montage.plans[2].id);
});

test('le son choisi se coupe quand le trait est dessus, pas le plan', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await pose(page, 'sv2').click();
	await auTrait(page, 10);
	await outil(page, 'Couper ici').click();
	await expect.poll(() => vivant.etat.vu.montage.pistes[0].parties.length).toBe(4);
	expect(suite(vivant)).toEqual(DEPART);
});

test('un outil impossible reste à sa place et dit pourquoi', async ({ page }) => {
	const { gestes } = await ouvrirPlein(page);
	await expect(outil(page, "Couper ici : le trait est trop près d'un bord")).toHaveAttribute('aria-disabled', 'true');
	await expect(outil(page, "Dupliquer : choisis d'abord un plan ou un son")).toHaveAttribute('aria-disabled', 'true');
	await outil(page, /^Couper ici/).click({ force: true });
	await pose(page, 'b').click();
	await expect(outil(page, 'Dupliquer')).not.toHaveAttribute('aria-disabled');
	await auTrait(page, 6);
	await expect(outil(page, 'Couper ici')).not.toHaveAttribute('aria-disabled');
	expect(gestes).toHaveLength(0);
});

test('enlever ce qui est avant garde l’image sous le trait ; après, il s’arrête là', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await auTrait(page, 6);
	await outil(page, 'Enlever ce qui est avant').click();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 3', 'c 6', 'd 3', 'e 4', 'f 2']);
	expect(vivant.etat.vu.montage.plans[1].debut_s).toBeCloseTo(4, 1);
	await expect(page.getByRole('slider', { name: 'Instant de la vidéo' })).toHaveAttribute('aria-valuenow', '4');
	await auTrait(page, 9);
	await outil(page, 'Enlever ce qui est après').click();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 3', 'c 2', 'd 3', 'e 4', 'f 2']);
	expect(vivant.gestes.map(({ geste }) => geste)).toEqual(['raccourcir', 'raccourcir']);
});

test('dupliquer pose le même juste après ; supprimer est à un « Annuler » près', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await outil(page, 'Dupliquer').click();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 5', 'neuf 5', 'c 6', 'd 3', 'e 4', 'f 2']);
	await outil(page, 'Supprimer').click();
	await expect.poll(() => suite(vivant)).toEqual(DEPART);
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 5', 'neuf 5', 'c 6', 'd 3', 'e 4', 'f 2']);
	await expect(page.locator('.morceau.plan')).toHaveCount(7);
});

test('détacher le son : le plan se tait et son double se pose sur une voix, en un seul envoi', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await pose(page, 'c').click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Détacher le son' }).click();
	await expect.poll(() => vivant.gestes.length).toBe(1);
	expect(vivant.gestes[0].geste).toBe('detacher');
	expect(quoi(vivant.gestes[0].changements)).toEqual(['poser_plan', 'poser_piste', 'poser_son']);
	const { plans, pistes } = vivant.etat.vu.montage;
	expect(plans[2].muet).toBe(true);
	expect(pistes.flatMap(({ parties }) => parties).find(({ morceau }) => morceau === 'compost')).toMatchObject({ debut_s: 9, depart_s: 0, duree_s: 6 });
	await expect(page.getByText('Voix 2', { exact: true })).toBeVisible();
	await pose(page, 'c').click({ button: 'right' });
	await expect(page.getByRole('menuitem', { name: 'Dupliquer' })).toBeVisible();
	await expect(page.getByRole('menuitem', { name: 'Détacher le son' })).toHaveCount(0);
});

test('détacher le son d’un plan accéléré est refusé en le disant, sans rien envoyer', async ({ page }) => {
	const vu = montagePlein();
	// Une copie : les plans du montage joué sont les mêmes objets d'un essai à l'autre.
	vu.montage.plans = vu.montage.plans.map((plan) => (plan.id === 'c' ? { ...plan, vitesse: 2 } : plan));
	const vivant = await ouvrirPlein(page, vu);
	await pose(page, 'c').click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Détacher le son' }).click();
	await expect(page.getByText('remets d\'abord ce plan à la vitesse 1×').last()).toBeVisible();
	expect(vivant.gestes).toEqual([]);
});

test('tirer un plan le change de rang, une fois lâché seulement', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const s = await pxParS(page);
	await tirer(page, pose(page, 'b'), 6.5 * s, 0, { tenir: true });
	expect(vivant.gestes).toHaveLength(0);
	const gauche = async (id: string) => (await pose(page, id).boundingBox())!.x;
	expect(await gauche('c')).toBeLessThan(await gauche('b'));
	await page.mouse.up();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'c 6', 'b 5', 'd 3', 'e 4', 'f 2']);
	expect(vivant.gestes).toHaveLength(1);
	expect(vivant.gestes[0]).toMatchObject({ geste: 'deplacer', changements: [{ quoi: 'poser_plan', rang: 2 }] });
});

test('tirer un bout raccourcit, colle au trait, et l’aimant coupé laisse libre', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await auTrait(page, 13);
	await pose(page, 'c').click();
	const s = await pxParS(page);
	await tirer(page, bout(page, 'c', 'fin'), -2 * s + 5);
	await expect.poll(() => vivant.gestes.length).toBe(1);
	const colle = vivant.etat.vu.montage.plans[2].duree_s;
	expect(colle).toBeCloseTo(4, 1);
	await outil(page, 'Aimant').click();
	await expect(outil(page, 'Aimant')).toHaveAttribute('aria-pressed', 'false');
	await tirer(page, bout(page, 'c', 'fin'), 5);
	await expect.poll(() => vivant.gestes.length).toBe(2);
	expect(vivant.etat.vu.montage.plans[2].duree_s).toBeGreaterThan(colle);
	expect(vivant.gestes.map(({ aimant }) => aimant)).toEqual([true, false]);
	await page.reload();
	await expect(outil(page, 'Aimant')).toHaveAttribute('aria-pressed', 'false');
});

test('un son se tire et colle au bord d’un plan', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const s = await pxParS(page);
	// De 16 vers 15,2 : la coupe entre « c » et « d » est à 15.
	await tirer(page, pose(page, 'sv3'), -1 * s + 4);
	await expect.poll(() => vivant.gestes.length).toBe(1);
	expect(vivant.gestes[0].geste).toBe('deplacer');
	expect(vivant.etat.vu.montage.pistes[0].parties.find(({ id }) => id === 'sv3')!.debut_s).toBe(15);
	expect(suite(vivant)).toEqual(DEPART);
});

test('Échap rend le son tiré à sa place sans rien envoyer', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const avant = await pose(page, 'sv3').boundingBox();
	await tirer(page, pose(page, 'sv3'), 60, 0, { tenir: true });
	await page.keyboard.press('Escape');
	await page.mouse.up();
	expect(await pose(page, 'sv3').boundingBox()).toEqual(avant);
	expect(vivant.gestes).toHaveLength(0);
});

test('un geste tenu pendant qu’une IA change le montage garde les deux', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const s = await pxParS(page);
	await tirer(page, pose(page, 'b'), 6.5 * s, 0, { tenir: true });
	await vivant.ailleurs((montage) => ({ ...montage, plans: montage.plans.filter(({ id }) => id !== 'a') }));
	await page.waitForTimeout(300);
	await page.mouse.up();
	// Le rang visé se recompte sans le plan parti : gardé tel quel, il poserait le nôtre une place trop loin.
	await expect.poll(() => suite(vivant)).toEqual(['c 6', 'b 5', 'd 3', 'e 4', 'f 2']);
	await expect(page.locator('.morceau.plan')).toHaveCount(5);
});

test('un deuxième geste pendant que le premier attend part après lui', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const lacher = await retenir(page, 'changer_montage');
	const s = await pxParS(page);
	await tirer(page, pose(page, 'b'), 6.5 * s);
	await pose(page, 'd').click();
	await outil(page, 'Supprimer').click();
	await expect(page.locator('.morceau.plan')).toHaveCount(5);
	expect(suite(vivant)).toEqual(DEPART);
	lacher();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'c 6', 'b 5', 'e 4', 'f 2']);
	expect(vivant.gestes.map(({ revision }) => revision)).toEqual([3, 4]);
});

test('un montage à regarder seulement ne se tire pas et le dit', async ({ page }) => {
	const vivant = await ouvrirPlein(page, montagePlein({ suite: { lecture_seule: true } }));
	const s = await pxParS(page);
	await tirer(page, pose(page, 'b'), 6.5 * s);
	await expect(outil(page, /^Dupliquer : mets Régie à jour/)).toHaveAttribute('aria-disabled', 'true');
	expect(vivant.gestes).toHaveLength(0);
	await expect(page.locator('[data-bout]')).toHaveCount(0);
});
