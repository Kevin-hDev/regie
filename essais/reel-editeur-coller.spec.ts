// Couper puis coller, sur les vraies commandes : une voix de la bibliothèque quitte le montage avec ses sous-titres, et revient avec.
import { expect } from '@playwright/test';
import { phrase } from './groupeJoue.ts';
import { ouvrirReel } from './montageReel.ts';
import { suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const COMMANDE = 'ControlOrMeta';

test('couper puis coller une voix rend ses sous-titres corrigés, et une seule annulation défait le collage', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const erreurs = suivreErreurs(page);
	reel.film('Voix/Au printemps.m4a', 'morceau.m4a');
	const { video, ecrit } = await ouvrirReel(page, reel);
	const lieux = await reel.deposer('Voix/Au printemps.m4a');
	// L'éditeur ouvert propose de poser ce qu'on dépose : ici, c'est dans la bibliothèque que la voix doit entrer.
	await page.getByRole('button', { name: 'Renoncer' }).click();
	await reel.agir<'ajouter_elements'>({ type: 'ajouter_elements', rayon: 'voix', lieux });
	const [{ id: element }] = await reel.agir<'bibliotheque'>({ type: 'bibliotheque' });
	await reel.agir<'ajouter_au_montage'>({ type: 'ajouter_au_montage', video, ajouts: [{ type: 'element', element }], copier: false, a_s: 1, remplace: null });
	const sons = async () => (await ecrit()).pistes.flatMap(({ parties }) => parties);
	await expect.poll(async () => (await sons()).length).toBe(1);
	const [{ id: voix, morceau: media }] = await sons();
	const phrases = [phrase('s1', 'Au printemps', 0, 0.8), { ...phrase('s2', 'on arrose les semis', 1, 1.9), corrigee: true }];
	await reel.agir<'changer_montage'>({ type: 'changer_montage', video, revision: (await ecrit()).revision, geste: 'sous_titres', aimant: true, changements: [{ quoi: 'poser_phrases', media, phrases }] });
	const dites = async () => (await ecrit()).sous_titres.medias;
	await expect(page.locator(`[data-partie="${media}/s2"]`)).toBeVisible();

	await page.locator(`[data-partie="${voix}"]`).click();
	await page.keyboard.press(`${COMMANDE}+x`);
	await expect.poll(async () => [(await sons()).length, await dites()]).toEqual([0, []]);
	expect((await ecrit()).medias.map(({ id }) => id)).not.toContain(media);
	await page.keyboard.press(`${COMMANDE}+v`);
	await expect.poll(async () => [(await sons()).length, await dites()]).toEqual([1, [{ media, phrases }]]);
	await expect(page.locator(`[data-partie="${media}/s2"]`)).toBeVisible();
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(async () => [(await sons()).length, await dites()]).toEqual([0, []]);
	expect(erreurs).toEqual([]);
});
