// Un montage entier sans toucher la souris, et le clavier qui ne se perd jamais en route.
import type { AjoutMontage } from '../ecrans/plateforme/contrat/AjoutMontage.ts';
import { ouvrirPlein, plan, pose, suite } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { travail } from './parolesDonnees.ts';
import { suivreErreurs } from './regard.ts';

/** Va jusqu'à l'élément avec Tab seul. */
async function jusqua(page: Page, cible: string): Promise<void> {
	for (let fois = 0; fois < 90; fois += 1) {
		if (await page.evaluate((voulu) => document.activeElement?.matches(voulu) ?? false, cible)) return;
		await page.keyboard.press('Tab');
	}
	throw new Error(`Tab ne mène pas à ${cible}`);
}
/** Ce qui a le clavier, à condition que son contour se voie. */
const auClavier = (page: Page) => page.evaluate(() => {
	const ici = document.activeElement as HTMLElement | null;
	const { outlineStyle, outlineWidth } = getComputedStyle(ici ?? document.body);
	return ici?.dataset.partie !== undefined && outlineStyle !== 'none' && Number.parseFloat(outlineWidth) > 0 ? ici.dataset.partie : null;
});

test('ajouter, choisir, couper, déplacer, raccourcir, supprimer, annuler : tout au clavier', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	let poser = (_ajouts: AjoutMontage[], _aS: number | null) => {};
	const vivant = await ouvrirPlein(page, undefined, { ajouter_au_montage: ({ ajouts, a_s }: { ajouts: AjoutMontage[]; a_s: number | null }) => { poser(ajouts, a_s); return travail('ajouter_au_montage', { type: 'fini', adresse: null }, 'v1'); } });
	poser = () => void vivant.ailleurs((montage) => ({ ...montage, plans: [plan('neuf', 'compost', 3), ...montage.plans] }));
	await expect(pose(page, 'a')).toBeVisible();

	await jusqua(page, '.grille-medias .media');
	await page.keyboard.press('Control+Enter');
	await page.keyboard.press('Meta+Enter');
	await expect.poll(() => suite(vivant)).toEqual(['neuf 3', 'a 4', 'b 5', 'c 6', 'd 3', 'e 4', 'f 2']);
	const ajouts = vivant.demandes.filter(({ type }) => type === 'ajouter_au_montage');
	expect(ajouts, 'Ctrl + Entrée est pour Windows').toHaveLength(1);
	expect(ajouts[0]).toMatchObject({ a_s: 0, ajouts: [{ type: 'fichier' }] });

	// Le moteur l'a avant l'écran : parti trop tôt, Tab dépasse sa place et ne la retrouve qu'au tour suivant.
	await expect(pose(page, 'neuf')).toBeVisible();
	await jusqua(page, '[data-partie="neuf"]');
	await page.keyboard.press('Enter');
	await expect(pose(page, 'neuf')).toHaveAttribute('aria-pressed', 'true');
	// Le trait est passé après la photo de 3 s : deux secondes en arrière.
	for (let fois = 0; fois < 12; fois += 1) await page.keyboard.press('Shift+ArrowLeft');
	await page.keyboard.press('Meta+b');
	await expect.poll(() => suite(vivant).slice(0, 3)).toEqual(['neuf 1', 'neuf 2', 'a 4']);
	const droite = vivant.etat.vu.montage.plans[1].id;
	await expect.poll(() => auClavier(page), { message: 'le clavier suit le morceau choisi' }).toBe(droite);

	await page.keyboard.press('Alt+ArrowRight');
	await expect.poll(() => vivant.etat.vu.montage.plans.map(({ id }) => id).indexOf(droite)).toBe(2);
	await expect.poll(() => auClavier(page)).toBe(droite);
	// Le trait est à 1 s ; le morceau commence maintenant à 5 s, et on y va par la règle.
	for (let fois = 0; fois < 30; fois += 1) await page.keyboard.press('Shift+ArrowRight');
	await page.keyboard.press('w');
	await expect.poll(() => suite(vivant).slice(0, 4)).toEqual(['neuf 1', 'a 4', 'neuf 1', 'b 5']);

	await page.keyboard.press('Delete');
	await expect.poll(() => suite(vivant).slice(0, 3)).toEqual(['neuf 1', 'a 4', 'b 5']);
	await expect.poll(() => auClavier(page), { message: 'le voisin prend le clavier' }).toBe('b');
	await expect(page.locator('[data-partie][aria-pressed=true]'), 'mais il n’est pas choisi').toHaveCount(0);
	await page.keyboard.press('Meta+z');
	await expect.poll(() => suite(vivant).slice(0, 4)).toEqual(['neuf 1', 'a 4', 'neuf 1', 'b 5']);
	await expect(page.locator('.morceau.plan')).toHaveCount(8);
	expect(erreurs).toEqual([]);
});

test('Maj F10 ouvre le menu du plan ; détacher le son rend le clavier au plan', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await expect(pose(page, 'c')).toBeVisible();
	await jusqua(page, '[data-partie="c"]');
	await page.keyboard.press('Shift+F10');
	const menu = page.getByRole('menu');
	await expect(menu).toBeVisible();
	await expect(menu.getByRole('menuitem').first()).toBeFocused();
	await page.keyboard.press('Escape');
	await expect(menu).toHaveCount(0);
	await expect(pose(page, 'c')).toBeFocused();
	await expect(pose(page, 'c'), 'Échap a fermé le menu, pas le choix').toHaveAttribute('aria-pressed', 'true');
	await page.keyboard.press('Shift+F10');
	for (let fois = 0; fois < 8 && !(await menu.getByRole('menuitem', { name: 'Détacher le son' }).evaluate((un) => un === document.activeElement)); fois += 1) await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	await expect.poll(() => vivant.gestes.map(({ geste }) => geste)).toEqual(['detacher']);
	await expect(menu).toHaveCount(0);
	await expect.poll(() => page.evaluate(() => (document.activeElement as HTMLElement).dataset.partie)).toBeDefined();
});

test('Échap ne choisit plus rien, et le clavier reste où il est', async ({ page }) => {
	await ouvrirPlein(page);
	await expect(pose(page, 'sv2')).toBeVisible();
	await jusqua(page, '[data-partie="sv2"]');
	await page.keyboard.press('Enter');
	await expect(pose(page, 'sv2')).toHaveAttribute('aria-pressed', 'true');
	await page.keyboard.press('Escape');
	await expect(pose(page, 'sv2')).toHaveAttribute('aria-pressed', 'false');
	await expect(pose(page, 'sv2')).toBeFocused();
});

test('sur la règle, les flèches restent à la règle : une image, pas deux', async ({ page }) => {
	await ouvrirPlein(page);
	await expect(pose(page, 'a')).toBeVisible();
	await jusqua(page, '.pistes-montage [role="slider"]');
	for (let fois = 0; fois < 15; fois += 1) await page.keyboard.press('ArrowRight');
	await expect(page.locator('.lecteur .instant')).toHaveText(/^0:00[.,]5$/);
});

test('dans la fenêtre de l’appli, ⌘ + agrandit les pistes et pas toute l’appli', async ({ page }) => {
	// La marque de la fenêtre arrive après le choix du banc et avant les raccourcis : eux seuls se croient dans l'appli.
	await page.addInitScript(() => {
		const guet = new MutationObserver(() => {
			if (document.querySelector('#racine > *') === null) return;
			(globalThis as unknown as Record<string, object>).__TAURI_INTERNALS__ = {};
			guet.disconnect();
		});
		guet.observe(document, { childList: true, subtree: true });
	});
	await ouvrirPlein(page);
	const zoom = () => page.evaluate(() => document.documentElement.style.getPropertyValue('--zoom'));
	const largeur = async () => (await pose(page, 'a').boundingBox())!.width;
	const depart = await largeur();
	const taille = await zoom();
	await page.keyboard.press('Meta+=');
	await expect.poll(largeur).toBeGreaterThan(depart * 1.2);
	expect(await zoom()).toBe(taille);
	await page.evaluate(() => { location.hash = '#/reglages/apparence'; });
	await expect(page.getByRole('region', { name: 'Taille du texte' })).toBeVisible();
	await page.keyboard.press('Meta+=');
	await expect.poll(zoom, { message: 'ailleurs, toute l’appli grandit' }).toBe('1.1');
});
