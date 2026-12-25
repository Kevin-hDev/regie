// L'onde de la voix, faite par le moteur : l'écran ne lit jamais la vidéo entière pour la dessiner.
import { expect, test, type Page } from '@playwright/test';
import { montage, partie, piste } from './montageDonnees.ts';
import { suivreErreurs } from './regard.ts';
import { jouer } from './videoDonnees.ts';

const voix = (page: Page) => page.locator('.piste.voix');
const PISTES = [piste('p1', partie('a', 'matin', 0))];

test('présente : dessinée d’après le moteur, sans aucune lecture de la vidéo par la page', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const lues: string[] = [];
	page.on('request', (demande) => { if (/\.(webm|mp4)$/.test(demande.url()) && !demande.url().endsWith('son.webm')) lues.push(demande.resourceType()); });
	const { envois } = await montage(page, { pistes: PISTES });
	await jouer(page);
	await expect(voix(page).locator('.onde path')).toHaveAttribute('d', /^M/);
	expect(envois('onde')).toEqual([{ type: 'onde', video: 'v1', chemin: 'vertical.webm' }]);
	expect(lues.length).toBeGreaterThan(0);
	expect(new Set(lues)).toEqual(new Set(['media']));
	expect(erreurs).toEqual([]);
});

test('sans son : dit, sans rien demander au moteur', async ({ page }) => {
	const { envois } = await montage(page, { pistes: PISTES, regler: ({ vue }) => { vue.mesures!.codec_son = null; } });
	await jouer(page);
	await expect(voix(page)).toContainText('Pas de son');
	expect(envois('onde')).toEqual([]);
});

test('silencieuse, ou illisible : la piste reste et le dit', async ({ page }) => {
	const refus = { onde: { code: 'fichier_illisible', message: 'Ce son ne se lit pas.', reessayable: false } as const };
	const garde: { onde?: (typeof refus)['onde'] } = refus;
	await montage(page, { pistes: PISTES, refus: garde, reponses: { onde: [] } });
	await jouer(page);
	await expect(voix(page).locator('.dans-rail')).toBeVisible();
	const illisible = await voix(page).locator('.dans-rail').innerText();
	delete garde.onde;
	await page.reload();
	await jouer(page);
	await expect(voix(page).locator('.dans-rail')).toBeVisible();
	expect(await voix(page).locator('.dans-rail').innerText()).not.toBe(illisible);
	await expect(page.locator('.morceau')).toBeVisible();
});
