// Les gestes de la bibliothèque sur les vraies commandes, faits à l'écran comme une personne.
import { expect, type Page } from '@playwright/test';
import { bouton } from './videoDonnees.ts';
import type { VraiBanc } from './vraiBanc.ts';

export const avis = (page: Page) => page.locator('.avis');
export const annuler = (page: Page) => avis(page).getByRole('button', { name: 'Annuler' }).click();

/** Ajoute les fichiers du dossier de choix qui vont dans cette rubrique ; `dit` : ce que Régie en annonce. */
export async function ajouter(page: Page, reel: VraiBanc, dit: string, rubrique = 'musiques'): Promise<void> {
	await page.goto(`${reel.adresse}/#/${rubrique}`);
	await page.getByRole('button', { name: 'Ajouter', exact: true }).first().click();
	await expect(avis(page)).toContainText(dit);
}

export async function choisir(page: Page, titre: string): Promise<void> {
	await page.getByRole('option', { name: titre }).click();
	await expect(page.getByRole('complementary').getByRole('heading', { level: 2 })).toHaveText(titre);
}

export async function noter(page: Page, champ: 'Titre' | 'Auteur' | 'Source' | 'Crédit', texte: string): Promise<void> {
	await bouton(page, `Modifier : ${champ}`).click();
	await page.getByRole('textbox', { name: champ, exact: true }).fill(texte);
	await page.keyboard.press('Enter');
	await expect(bouton(page, `Modifier : ${champ}`)).toBeVisible();
}

export async function noterLicence(page: Page, nom: string, dernierJour?: string): Promise<void> {
	await bouton(page, 'Choisir la licence').click();
	const fenetre = page.getByRole('dialog', { name: 'Licence' });
	await fenetre.getByRole('option', { name: nom, exact: true }).click();
	if (dernierJour !== undefined) await fenetre.getByRole('textbox', { name: /^Dernier jour/ }).fill(dernierJour);
	await fenetre.getByRole('button', { name: 'Noter cette licence' }).click();
	await expect(fenetre).toHaveCount(0);
}
