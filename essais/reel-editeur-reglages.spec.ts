// Régler sur les vraies commandes : chaque réglage change le montage enregistré, et Annuler le remet.
import { expect, type Page } from '@playwright/test';
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import { partie } from './montagePlein.ts';
import { tirer } from './montageDonnees.ts';
import { fond, ouvrirReel, outil, plans } from './montageReel.ts';
import { suivreErreurs } from './regard.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const volet = (page: Page) => page.getByRole('region', { name: 'Réglages', exact: true });
const glisser = (nom: string, valeur: string) => (page: Page) => volet(page).getByRole('slider', { name: nom, exact: true }).fill(valeur);
const basculer = (nom: string) => (page: Page) => volet(page).getByRole('switch', { name: nom }).click();
const appuyer = (nom: string) => (page: Page) => volet(page).getByRole('button', { name: nom, exact: true }).click();
const menu = (nom: string, choix: string) => async (page: Page) => { await volet(page).getByRole('button', { name: nom }).click(); await page.getByRole('menuitemradio', { name: choix }).click(); };
type Reglage = [faire: (page: Page) => Promise<void>, attendu: (montage: Montage) => unknown, valeur: unknown];

/** Fait chaque réglage et lit ce que Régie a enregistré, puis les annule tous, un par un. */
async function essayer(page: Page, ecrit: () => Promise<Montage>, reglages: Reglage[]): Promise<void> {
	const etapes = [fond(await ecrit())];
	for (const [faire, lire, valeur] of reglages) {
		await faire(page);
		await expect.poll(async () => lire(await ecrit())).toEqual(valeur);
		etapes.push(fond(await ecrit()));
	}
	for (const etape of etapes.slice(0, -1).toReversed()) {
		await outil(page, 'Annuler').click();
		await expect.poll(async () => fond(await ecrit())).toEqual(etape);
	}
}
async function ouvrirSurUnPlan(page: Page, reel: VraiBanc) {
	const ouvert = await ouvrirReel(page, reel);
	await plans(page).nth(0).click();
	await expect(volet(page).getByRole('tab', { name: 'Image' })).toBeVisible();
	await page.locator('.pistes-montage .graduations').click({ position: { x: 20, y: 6 } });
	await expect(page.locator('.cadre-plan')).toHaveAttribute('data-pris', 'true');
	return ouvert;
}

test('l’image d’un plan : chaque réglage s’enregistre, et chaque Annuler le remet', async ({ page, reel }) => {
	test.setTimeout(120_000);
	const erreurs = suivreErreurs(page);
	const { ecrit } = await ouvrirSurUnPlan(page, reel);
	const cadrage = ({ plans: [premier] }: Montage) => premier.cadrage;
	const { width, height } = (await page.locator('.lecteur canvas').boundingBox())!;
	await essayer(page, ecrit, [
		[(ici) => volet(ici).getByRole('radio', { name: 'Tout montrer' }).click(), (vu) => cadrage(vu).mode, 'tout_montrer'],
		[glisser('Zoom', '-30'), (vu) => cadrage(vu).zoom, 0.5],
		[glisser('Rotation', '45'), (vu) => cadrage(vu).rotation, 45],
		[glisser('Gauche-droite', '0.1'), (vu) => cadrage(vu).x, 0.1],
		[glisser('Haut-bas', '-0.1'), (vu) => cadrage(vu).y, -0.1],
		[glisser('Opacité', '0.5'), (vu) => cadrage(vu).opacite, 0.5],
		[appuyer('Retourner'), (vu) => cadrage(vu).miroir, true],
		[async (ici) => { await appuyer('Recadrer')(ici); await glisser('Bord gauche', '0.2')(ici); }, (vu) => cadrage(vu).coupe, { gauche: 0, haut: 0, droite: 0.2, bas: 0 }],
		[(ici) => tirer(ici, ici.locator('.recadrer [data-bord="bas"]'), 0, height * -0.25), (vu) => Math.round(cadrage(vu).coupe.bas * 20) / 20, 0.25],
		[async (ici) => { await appuyer('Recadrer')(ici); await tirer(ici, ici.locator('.cadre-plan'), width * 0.2, 0); }, (vu) => Math.round(cadrage(vu).x * 20) / 20, 0.3],
	]);
	expect(erreurs).toEqual([]);
});

test('le son d’un plan, une musique, le format : chaque réglage s’enregistre, et chaque Annuler le remet', async ({ page, reel }) => {
	test.setTimeout(120_000);
	const { video, ecrit } = await ouvrirSurUnPlan(page, reel);
	const { revision, plans: [semis] } = await ecrit();
	await reel.agir<'changer_montage'>({
		type: 'changer_montage', video, revision, geste: 'ajouter', aimant: true,
		changements: [{ quoi: 'poser_piste', id: 'pm', sorte: 'musique', coupee: false }, { quoi: 'poser_son', piste: 'pm', son: partie('air', semis.media, 0, 3) }],
	});
	await expect(page.locator('[data-partie="air"]')).toBeVisible();
	await volet(page).getByRole('tab', { name: 'Son' }).click();
	const premier = ({ plans: [un] }: Montage) => un;
	await essayer(page, ecrit, [
		[glisser('Volume', '-9'), (vu) => premier(vu).volume, -9],
		[glisser('Fondu de début', '0.5'), (vu) => premier(vu).fondu_debut_s, 0.5],
		[glisser('Fondu de fin', '0.4'), (vu) => premier(vu).fondu_fin_s, 0.4],
		[basculer('Couper le son'), (vu) => premier(vu).muet, true],
		[basculer('Compte comme une voix'), (vu) => premier(vu).compte_comme_voix, false],
	]);

	await page.locator('[data-partie="air"]').click();
	const air = ({ pistes }: Montage) => pistes.find(({ id }) => id === 'pm')!.parties[0];
	await essayer(page, ecrit, [
		[glisser('Volume', '-20'), (vu) => air(vu).volume, -20],
		[glisser('Vitesse', '1.2'), (vu) => air(vu).vitesse, 1.2],
		[basculer('Garder la hauteur du son'), (vu) => air(vu).garder_hauteur, false],
		[basculer('Baisser sous la voix'), (vu) => air(vu).baisse_db, 10],
		[glisser('De combien', '18'), (vu) => air(vu).baisse_db, 18],
		[basculer('Baisser sous la voix'), (vu) => air(vu).baisse_db ?? null, null],
	]);

	await page.keyboard.press('Escape');
	await expect(volet(page)).toContainText('Rien de choisi');
	await essayer(page, ecrit, [
		[(ici) => volet(ici).getByRole('radio', { name: '4:5' }).click(), (vu) => vu.format.proportions, '4:5'],
		[menu('Images par seconde', '60'), (vu) => vu.format.images_par_s, 60],
		[menu('Fond', 'Blanc'), (vu) => vu.format.fond, 'blanc'],
	]);
});

test('une IA change le même plan pendant qu’on tire l’image : son réglage et le nôtre s’enregistrent', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const { video, ecrit } = await ouvrirSurUnPlan(page, reel);
	const { revision, plans: [semis] } = await ecrit();
	const { height } = (await page.locator('.lecteur canvas').boundingBox())!;
	await tirer(page, page.locator('.cadre-plan'), 0, height * 0.2, { tenir: true });
	await reel.agir<'changer_montage'>({ type: 'changer_montage', video, revision, geste: 'cadrer', aimant: true, changements: [{ quoi: 'poser_plan', plan: { ...semis, volume: -6, cadrage: { ...semis.cadrage, opacite: 0.5 } }, rang: 0 }] });
	// Le temps que l'annonce arrive à l'écran, geste toujours tenu.
	await page.waitForTimeout(800);
	await page.mouse.up();
	await expect.poll(async () => (await ecrit()).plans[0].cadrage.y).toBeGreaterThan(0.1);
	expect((await ecrit()).plans[0]).toMatchObject({ id: semis.id, volume: -6, cadrage: { opacite: 0.5, zoom: 1 } });
});
