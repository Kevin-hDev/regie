// Les habitudes sur les vraies commandes : la page se relit pour la semaine et l'heure, l'ordinateur répond, et l'on revient à une sauvegarde.
import { creerCompte, dossier } from './gestesControle.ts';
import { capture, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { expect } from '@playwright/test';
import { test, type VraiBanc } from './vraiBanc.ts';
import type { Page } from './page.ts';

const aller = (page: Page, reel: VraiBanc, adresse: string) => page.goto(`${reel.adresse}/#/${adresse}`);
const comptes = async (reel: VraiBanc) => (await reel.agir<'demarrage'>({ type: 'demarrage' })).atelier!.fiche.comptes;
const nommer = async (reel: VraiBanc, nom: string) => reel.agir<'changer_comptes'>({ type: 'changer_comptes', comptes: (await comptes(reel)).map((compte) => ({ ...compte, nom })) });

async function preparer(page: Page, reel: VraiBanc) {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
}

test('la semaine et l’heure choisies se lisent partout, et l’ordinateur répond', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await reel.agir<'changer_comptes'>({ type: 'changer_comptes', comptes: (await comptes(reel)).map((compte) => ({ ...compte, heure: '18:30' })) });
	await aller(page, reel, 'reglages/general');
	await page.getByRole('button', { name: 'Autoriser les notifications' }).click();
	await expect(page.getByRole('button', { name: 'Autoriser les notifications' })).toHaveCount(0);
	const ouvrir = page.getByRole('switch', { name: "Ouvrir Régie avec l'ordinateur" });
	// Un réglage qui ne change rien à la semaine ni à l'heure ne relit pas la page.
	await page.evaluate(() => Object.assign(window, { avant: true }));
	await ouvrir.click();
	await expect(ouvrir).toBeChecked();
	await page.waitForTimeout(500);
	expect(await page.evaluate(() => 'avant' in window)).toBe(true);
	for (const [menu, valeur] of [["Format de l'heure", '12 heures (6:30 PM)'], ['Premier jour de la semaine', 'Dimanche']]) {
		await page.evaluate(() => Object.assign(window, { avant: true }));
		await page.getByRole('button', { name: new RegExp(`^${menu}`) }).click();
		await page.getByRole('menuitemradio', { name: valeur, exact: true }).click();
		await expect.poll(() => page.evaluate(() => 'avant' in window)).toBe(false);
		await expect(page.getByRole('button', { name: new RegExp(`^${menu}`) })).toContainText(valeur);
	}
	await aller(page, reel, 'reglages/comptes');
	await page.getByRole('region', { name: 'Comptes' }).getByRole('button', { expanded: false }).click();
	const heure = page.getByRole('textbox', { name: 'Heure de sortie habituelle' });
	await expect(heure).toHaveValue('6:30 PM');
	await heure.fill('19h15');
	await heure.press('Enter');
	await expect.poll(async () => (await comptes(reel))[0].heure).toBe('19:15');
	await expect(heure).toHaveValue('7:15 PM');
	await aller(page, reel, 'calendrier');
	await expect(page.locator('section[data-cible]').first()).toBeVisible();
	expect(await page.locator('section[data-cible]').first().getAttribute('data-cible').then((cle) => new Date(`${cle}T12:00:00Z`).getUTCDay())).toBe(0);
	await capture(page, 'reel-habitudes-calendrier');
	expect(erreurs).toEqual([]);
});

test('sauvegarder, revenir, puis annuler le retour', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await nommer(reel, 'Avant');
	await aller(page, reel, 'reglages/dossiers');
	const zone = page.getByRole('region', { name: 'Sauvegardes' });
	await zone.getByRole('button', { name: 'Sauvegarder maintenant' }).click();
	await expect(page.locator('.avis')).toContainText('Sauvegarde faite.');
	await nommer(reel, 'Après');
	await zone.getByRole('button', { name: /^Toutes les sauvegardes/ }).click();
	await zone.getByRole('listitem').filter({ hasText: 'À ta demande' }).getByRole('button', { name: /^Revenir à celle-ci/ }).click();
	await expect(page.locator('.avis')).toContainText('Régie est revenue au');
	await expect.poll(async () => (await comptes(reel))[0].nom).toBe('Avant');
	await expect(zone.getByRole('listitem').filter({ hasText: 'Avant un retour' })).toHaveCount(1);
	await capture(page, 'reel-habitudes-retour');
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(async () => (await comptes(reel))[0].nom).toBe('Après');
	await expect(bouton(page, 'Sauvegarder maintenant')).toBeVisible();
	expect(erreurs).toEqual([]);
});
