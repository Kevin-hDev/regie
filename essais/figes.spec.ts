// Les images arrêtées sur la règle du temps : y aller, les dire voulues, et en faire une erreur à ne plus refaire.
import { expect, test, type Page } from '@playwright/test';
import { avec, compte, controlee, lecon, point } from './controleDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { FAIT, lecture, retour } from './videoDonnees.ts';

const FIGES = [{ debut_s: 3, fin_s: 5.1, voulu: false }, { debut_s: 8, fin_s: 9.6, voulu: true }];
const marque = (page: Page, nom: RegExp) => page.locator('.regle').getByRole('button', { name: nom });
const COURTE = lecon('f', 'Image figée', { verification: { type: 'fige', des_s: 0.3 } });
const PREMIERE = /^Image arrêtée 2,1\ss, de 0:03,0 à 0:05,1$/;

test('une marque par passage, distincte des retours : le survol la dit, un clic y mène la vidéo', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await controlee(page, { controle: { figes: FIGES }, regler: (etat) => { etat.fiche.retours = [retour('r', 3, 'Trop long ici.')]; } });
	await expect(page.locator('.regle .fige')).toHaveCount(2);
	await marque(page, PREMIERE).hover();
	await expect(page.getByRole('tooltip')).toContainText('de 0:03,0 à 0:05,1');
	await capture(page, 'figes-survol');
	// Au même instant, le retour et l'image arrêtée ne se couvrent pas.
	const [repere, fige] = await Promise.all([page.locator('.regle .repere').boundingBox(), marque(page, PREMIERE).boundingBox()]);
	expect(repere!.y + repere!.height).toBeLessThanOrEqual(fige!.y + 1);
	await marque(page, PREMIERE).click();
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(3, 1);
	expect((await lecture(page)).arretee).toBe(true);
	await expect(page.getByRole('menu', { name: PREMIERE })).toBeVisible();
	await capture(page, 'figes-menu');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('au clavier : le nom se lit, « C’est voulu » s’enregistre, se reprend, et la marque reste', async ({ page }) => {
	const joue = await controlee(page, { controle: { figes: FIGES } });
	await marque(page, PREMIERE).focus();
	await page.keyboard.press('Shift');
	await page.keyboard.press('Enter');
	const voulu = page.getByRole('menuitemcheckbox', { name: "C'est voulu" }).first();
	await expect(voulu).toBeFocused();
	await page.keyboard.press('Enter');
	await expect.poll(() => joue.envois('vouloir')).toEqual([{ type: 'vouloir', video: 'v1', passage: { debut_s: 3, fin_s: 5.1 }, voulu: true }]);
	await expect(voulu).toBeChecked();
	await expect(page.locator('.regle .fige[data-actif]')).toHaveCount(2);
	await page.keyboard.press('Enter');
	await expect.poll(() => joue.envois('vouloir').at(-1)).toMatchObject({ voulu: false });
	await expect(voulu).not.toBeChecked();
	await page.keyboard.press('Escape');
	await expect(marque(page, PREMIERE)).toBeFocused();
});

test('« Ne plus refaire » sur une image arrêtée : la feuille reprend sa seconde et un seuil qui la signale', async ({ page }) => {
	const joue = await controlee(page, { comptes: [compte('c', 'Cuisine du soir')], controle: { figes: [{ debut_s: 6, fin_s: 7.2, voulu: false }] }, reponses: { ecrire_lecon: FAIT } });
	await marque(page, /^Image arrêtée/).press('Enter');
	await expect(page.getByRole('menuitemcheckbox', { name: "C'est voulu" })).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	const feuille = page.getByRole('dialog', { name: 'Ne plus refaire' });
	await expect(feuille).toContainText('Exemple : « Recette du pain », à 0:06');
	await expect(feuille.getByRole('slider')).toHaveValue('1.2');
	await capture(page, 'figes-ne-plus-refaire');
	await feuille.getByRole('button', { name: 'Noter' }).press('Enter');
	await expect.poll(() => joue.envois('ecrire_lecon')).toEqual([{ type: 'ecrire_lecon', lecon: null, consigne: { phrase: 'Image arrêtée trop longtemps', exemple: { video: 'v1', instant_s: 6 }, verification: { type: 'fige', des_s: 1.2 }, compte: null, au_repos: false } }]);
	await expect(feuille).toHaveCount(0);
	await expect(marque(page, /^Image arrêtée/)).toBeFocused();
});

test('des passages serrés restent tous atteignables, à 640 px aussi', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	await controlee(page, { lecons: [COURTE], points: avec(point('figes', 'a_regler', [{ type: 'fige', debut_s: 5, fin_s: 6 }], { lecons: ['f'] })), controle: { figes: [5, 5.2, 5.4, 5.6, 11.5].map((debut_s) => ({ debut_s, fin_s: debut_s + 0.5, voulu: false })) } });
	const marques = page.locator('.regle .fige');
	await expect(marques).toHaveCount(5);
	const boites = await marques.evaluateAll((toutes) => toutes.map((une) => { const { left, right } = une.getBoundingClientRect(); return { left, right, vue: document.elementFromPoint((left + right) / 2, une.getBoundingClientRect().top + 8)?.closest('.fige') === une }; }));
	expect(boites.every(({ vue }) => vue)).toBe(true);
	expect(boites.every(({ left, right }) => right - left >= 23)).toBe(true);
	expect(boites.every(({ right }, rang) => right <= (boites[rang + 1]?.left ?? 640) + 0.5)).toBe(true);
	await page.locator('.regle').scrollIntoViewIfNeeded();
	await capture(page, 'figes-640');
});

test('sans passage, la règle garde sa hauteur ; dans le volet, une phrase y mène aussi', async ({ page }) => {
	const joue = await controlee(page, { lecons: [COURTE], points: avec(point('figes', 'a_regler', [{ type: 'fige', debut_s: 3, fin_s: 5.1 }], { lecons: ['f'] })) });
	await expect(page.locator('.regle')).toBeVisible();
	await expect(page.locator('.regle .figes')).toHaveCount(0);
	await page.getByRole('tabpanel').getByRole('button', { name: /^Image arrêtée/ }).press('Enter');
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(3, 1);
	joue.etat.controle!.figes = FIGES;
	await joue.dire();
	await expect(page.locator('.regle .fige')).toHaveCount(2);
});
