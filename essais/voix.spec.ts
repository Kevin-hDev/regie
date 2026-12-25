// L'onde de la voix, faite par le moteur : l'écran ne lit jamais la vidéo entière pour la dessiner.
import { expect, test, type Page } from '@playwright/test';
import { montage, partie, piste } from './montageDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { suivreErreurs } from './regard.ts';
import { retenir } from './bancJoue.ts';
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
	const refus = { onde: REFUS.sonIllisible };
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

test('un son déjà dessiné ne se redemande que si le fichier change, et reste là en attendant', async ({ page }) => {
	const { envois, etat, dire } = await montage(page, { pistes: PISTES });
	await jouer(page);
	const dessin = voix(page).locator('.onde path');
	await expect(dessin).toHaveAttribute('d', /^M/);
	await page.goto('/#/videos/toutes');
	await expect(voix(page)).toHaveCount(0);
	await page.goto('/#/video/v1?onglet=musique');
	await expect(dessin).toHaveAttribute('d', /^M/);
	expect(envois('onde')).toHaveLength(1);
	// Exporté à nouveau sous le même nom.
	const rendre = await retenir(page, 'onde');
	etat.fichiers[0]!.adresse = `m/refait/${etat.fichiers[0]!.nom}`;
	const redemande = page.waitForRequest((demande) => demande.postData()?.startsWith('{"type":"onde"') === true);
	await dire();
	await redemande;
	await expect(dessin).toHaveAttribute('d', /^M/);
	rendre();
	await expect(dessin).toHaveAttribute('d', /^M/);
});
