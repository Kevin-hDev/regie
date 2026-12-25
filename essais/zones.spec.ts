// Le texte caché par les boutons d'un réseau : la planche, le jugement, et les zones sur la vidéo du lecteur.
import { expect, test } from '@playwright/test';
import type { ImagePlanche } from '../ecrans/plateforme/contrat/ImagePlanche.ts';
import { retenir } from './bancJoue.ts';
import { avec, compte, controlee, point, pointDe } from './controleDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const A_REGARDER = { points: avec(point('zones', 'pas_verifie', [{ type: 'a_regarder' }])) };
const IMAGES: ImagePlanche[] = Array.from({ length: 12 }, (_, rang) => ({ instant_s: rang + 0.5, adresse: 'm/affiche.jpg' }));

test('les images ne se demandent qu’en ouvrant la feuille, et leurs places sont gardées d’avance', async ({ page }) => {
	const joue = await controlee(page, { ...A_REGARDER, reponses: { planche: IMAGES } });
	await expect(pointDe(page, 'Texte caché')).toBeVisible();
	expect(joue.envois('planche')).toEqual([]);
	const lacher = await retenir(page, 'planche');
	await bouton(page, 'Regarder').click();
	const feuille = page.getByRole('dialog', { name: 'Texte caché par les boutons' });
	await expect(feuille.locator('.vignette')).toHaveCount(12);
	await expect(feuille.getByRole('button', { name: "Rien n'est caché" })).toBeDisabled();
	const avant = await feuille.locator('.planche').evaluate((planche) => planche.scrollHeight);
	lacher();
	await expect(feuille.getByRole('img')).toHaveCount(12);
	expect(await feuille.locator('.planche').evaluate((planche) => planche.scrollHeight)).toBe(avant);
	expect(joue.envois('planche')).toEqual([{ type: 'planche', video: 'v1' }]);
});

test('les zones du réseau choisi, sa réserve et sa date ; « Rien n’est caché » au clavier règle le point', async ({ page }) => {
	const joue = await controlee(page, { ...A_REGARDER, comptes: [compte('c', 'Cuisine du soir', ['instagram', 'facebook'])], reponses: { planche: IMAGES } });
	await bouton(page, 'Regarder').press('Enter');
	const feuille = page.getByRole('dialog');
	await expect(feuille.getByRole('radio', { name: 'Instagram' })).toBeChecked();
	await expect(feuille).toContainText('une publication ordinaire en cache moins');
	await expect(feuille).toContainText(/Relevé le 25\sdéc\. par Régie\./);
	await expect(feuille).toContainText('Régie ne sait pas où sont les boutons sur Facebook');
	await expect(feuille.locator('.vignette').first().locator('.zones-cachees i').first()).toBeVisible();
	await capture(page, 'zones-feuille');
	await sansFauteGrave(page);
	await feuille.getByRole('radio', { name: 'YouTube' }).click();
	await expect(feuille).toContainText('Zones mesurées par des tiers');
	await feuille.getByRole('button', { name: "Rien n'est caché" }).press('Enter');
	await expect(feuille).toHaveCount(0);
	expect(joue.envois('juger')).toEqual([{ type: 'juger', video: 'v1', sujet: { type: 'zones' }, verdict: 'bon', pour: 'x', raison: null }]);
	await expect(page.locator('.vers-controle')).toHaveText('Prête');
	await expect(bouton(page, 'Reprendre : Texte caché par les boutons')).toBeFocused();
});

test('« Quelque chose est caché » laisse le point à régler', async ({ page }) => {
	await controlee(page, { ...A_REGARDER, reponses: { planche: IMAGES } });
	await bouton(page, 'Regarder').click();
	await page.getByRole('dialog').getByRole('button', { name: 'Quelque chose est caché' }).click();
	await expect(pointDe(page, 'Texte caché')).toHaveAttribute('data-etat', 'a_regler');
	await expect(pointDe(page, 'Texte caché')).toContainText('à corriger');
	await expect(page.locator('.vers-controle')).toHaveText('Il manque 1 chose');
});

test('les zones se posent sur la vidéo du lecteur, et s’enlèvent', async ({ page }) => {
	await controlee(page, { ...A_REGARDER, reponses: { planche: IMAGES } });
	await bouton(page, 'Regarder').click();
	await page.getByRole('dialog').getByRole('button', { name: 'Voir sur la vidéo' }).press('Enter');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	const zone = page.locator('.lecteur .zones-cachees i').first();
	await expect(zone).toBeVisible();
	await capture(page, 'zones-lecteur');
	const [cadre, video] = await Promise.all([page.locator('.lecteur .zones-cachees').boundingBox(), page.locator('.lecteur video').boundingBox()]);
	expect(Math.abs(cadre!.width - video!.width)).toBeLessThan(2);
	expect(Math.abs(cadre!.height - video!.height)).toBeLessThan(2);
	const enlever = bouton(page, 'Enlever les zones de TikTok');
	await enlever.press('Enter');
	await expect(zone).toHaveCount(0);
	await expect(page.locator('.volet-controle .bouton:focus')).toHaveCount(1);
});

test('la planche ratée se dit, et se réessaie', async ({ page }) => {
	const joue = await controlee(page, { ...A_REGARDER, refus: { planche: REFUS.sonIllisible } });
	await bouton(page, 'Regarder').click();
	const feuille = page.getByRole('dialog');
	await expect(feuille).toContainText(REFUS.sonIllisible.message);
	for (const verdict of ["Rien n'est caché", 'Quelque chose est caché']) await expect(feuille.getByRole('button', { name: verdict })).toBeDisabled();
	await feuille.getByRole('button', { name: 'Réessayer' }).click();
	await expect.poll(() => joue.envois('planche').length).toBeGreaterThan(1);
	await capture(page, 'zones-ratee');
});
