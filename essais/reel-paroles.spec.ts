// Les paroles sur les vraies commandes : installer le modèle, écouter, corriger, emporter les sous-titres. Le programme qui écoute
// et celui qui télécharge sont des faux : rien ne touche au réseau.
import { expect } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import { annuler, arreter, corriger, dites, ecouter, noterBoutons, potager, rouvrir, saisie, PHRASES_DITES, SORTIES } from './gestesParoles.ts';
import { REFUS } from './motsDuMoteur.ts';
import { lignes, volet } from './parolesDonnees.ts';
import { suivreErreurs } from './regard.ts';
import { bouton, lecture } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

test('installer le modèle, la connexion coupée puis reprise, et écouter', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const { ecoute } = await potager(page, reel, { modele: false });
	ecoute.couper();
	await volet(page).getByRole('button', { name: /^Télécharger/ }).click();
	await expect(volet(page).getByRole('alert')).toHaveText(REFUS.coupe.message);
	ecoute.reprendre();
	await bouton(page, 'Reprendre le téléchargement').click();
	await ecouter(page);
	expect(erreurs).toEqual([]);
});

test('pendant l’écoute : l’avancée, qui se retrouve en revenant, et « Arrêter »', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const { ecoute } = await potager(page, reel);
	ecoute.bloquer();
	await bouton(page, 'Écouter la vidéo').click();
	await expect(volet(page)).toContainText('Écoute de la vidéo : 15 %');
	await page.getByRole('link', { name: 'Accueil' }).click();
	await expect(volet(page)).toHaveCount(0);
	await page.goBack();
	await expect(volet(page)).toContainText('Écoute de la vidéo : 15 %');
	await arreter(page).click();
	await expect(bouton(page, 'Écouter la vidéo')).toBeVisible();
	await expect(volet(page).getByRole('progressbar')).toHaveCount(0);
	await expect(volet(page).getByRole('alert')).toHaveCount(0);
	await expect(lignes(page)).toHaveCount(0);
	await bouton(page, 'Écouter la vidéo').click();
	await expect(volet(page)).toContainText('15 %');
	const boutons = await noterBoutons(page);
	ecoute.debloquer();
	await dites(page).toHaveText(PHRASES_DITES);
	const vus = await boutons();
	expect(vus.length).toBeGreaterThan(0);
	expect(vus).not.toContain('Écouter la vidéo');
	expect(erreurs).toEqual([]);
});

test('corriger : la correction reste, « Annuler » rend l’ancienne, un texte vide retire la phrase', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const { video } = await potager(page, reel);
	await ecouter(page);
	await corriger(page, 1, 'On sème des radis.');
	await rouvrir(page, reel, video);
	await dites(page).toHaveText(['Bonjour à tous.', 'On sème des radis. corrigée']);
	await corriger(page, 1, 'On mange des radis.');
	await dites(page).toHaveText(['Bonjour à tous.', 'On mange des radis. corrigée']);
	await annuler(page, 'Phrase corrigée');
	await dites(page).toHaveText(['Bonjour à tous.', 'On sème des radis. corrigée']);
	await corriger(page, 0, '');
	await dites(page).toHaveText(['On sème des radis. corrigée']);
	await rouvrir(page, reel, video);
	await dites(page).toHaveText(['On sème des radis. corrigée']);
	await expect(saisie(page)).toHaveCount(0);
	expect(erreurs).toEqual([]);
});

test('réécouter remplace la correction, et ⌘Z rend les paroles d’avant', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await potager(page, reel);
	await ecouter(page);
	await corriger(page, 1, 'On sème des radis.');
	await bouton(page, 'Réécouter').click();
	await bouton(page, 'Remplacer les paroles').click();
	await dites(page).toHaveText(PHRASES_DITES);
	await expect(bouton(page, 'Réécouter')).toBeFocused();
	await page.keyboard.press('ControlOrMeta+z');
	await dites(page).toHaveText(['Bonjour à tous.', 'On sème des radis. corrigée']);
	expect(erreurs).toEqual([]);
});

const SRT = '1\n00:00:00,100 --> 00:00:01,000\nBonjour à tous.\n\n2\n00:00:01,000 --> 00:00:02,000\nOn plante des radis.\n\n';

test('les deux formats de sous-titres sortent dans le dossier choisi, entiers', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await potager(page, reel);
	await ecouter(page);
	for (const format of ['srt', 'vtt']) {
		await bouton(page, 'Exporter les sous-titres').click();
		await page.getByRole('menuitem', { name: new RegExp(`\\.${format}`) }).click();
		await expect(page.locator('.avis', { hasText: `Potager.${format}` })).toBeVisible();
	}
	const lu = (nom: string) => readFileSync(reel.chemin(`${SORTIES}/${nom}`), 'utf8');
	expect(readdirSync(reel.chemin(SORTIES)).sort()).toEqual(['Potager.srt', 'Potager.vtt']);
	expect(lu('Potager.srt')).toBe(SRT);
	expect(lu('Potager.vtt')).toBe(`WEBVTT\n\n${SRT.replaceAll(',', '.')}`);
	expect(erreurs).toEqual([]);
});

test('chercher « radis » mène à la vidéo, sur ses paroles, à l’instant de la phrase', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const { video } = await potager(page, reel);
	await ecouter(page);
	await page.goto(`${reel.adresse}/#/recherche?q=radis`);
	await page.locator('.passage', { hasText: 'On plante des radis.' }).click();
	await expect(page).toHaveURL(new RegExp(`/video/${video}\\?onglet=paroles&instant=1$`));
	await dites(page).toHaveText(PHRASES_DITES);
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(1, 1);
	expect(erreurs).toEqual([]);
});

test('une écoute qui rate le dit, et recommencer aboutit', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const { ecoute } = await potager(page, reel);
	ecoute.echouer();
	await bouton(page, 'Écouter la vidéo').click();
	await expect(volet(page).getByRole('alert')).toHaveText(REFUS.ecouteRatee.message);
	await expect(lignes(page)).toHaveCount(0);
	ecoute.reussir();
	await ecouter(page);
	await expect(volet(page).getByRole('alert')).toHaveCount(0);
	expect(erreurs).toEqual([]);
});

test('une vidéo sans son : l’écran le dit et ne propose pas d’écouter', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await potager(page, reel, { recette: 'court.mp4' });
	await expect(volet(page)).toContainText(REFUS.sansSon.message);
	await expect(volet(page).getByRole('button')).toHaveCount(0);
	expect(erreurs).toEqual([]);
});
