// La page « Automations » : la liste et sa fiche, les deux façons de la remplir, et ce qui arrive quand Fewchat refuse.
import { expect, test, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import { banc, CONNECTE, IL_Y_A, LUES, NOTEE } from './automationsDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

test.use({ timezoneId: 'Europe/Paris' });

const lignes = (page: Page) => page.getByRole('listbox', { name: 'Automations', exact: true }).getByRole('option');
const fiche = (page: Page) => page.getByRole('complementary', { name: "Fiche de l'automation" });
const bouton = (page: Page, nom: string) => page.getByRole('button', { name: nom, exact: true });
const saisie = (page: Page, nom: string) => page.getByRole('dialog').getByLabel(nom);
const combien = (demandes: Action[], type: Action['type']) => demandes.filter((une) => une.type === type).length;
const REFUS = { code: 'demande_invalide' as const, message: 'Fewchat a refusé ce mot de passe. Vérifie-le, puis recommence.', reessayable: false };

test('la liste dit le mot et l’état, la fiche dit ce qui part et mène à la publication', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { demandes } = await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await expect(lignes(page)).toHaveCount(3);
	await expect(lignes(page).first()).toContainText('« pain », « recette »');
	await expect(lignes(page).nth(2)).toContainText('Coupée');
	await expect(lignes(page).nth(2)).toContainText('Un premier contact');
	await expect(page.getByText(/^2 en service, Fewchat lu/)).toBeVisible();
	for (const mots of ['la.cuisine.simple', '1 284', 'Tu veux la recette du pain sans pétrir ?', 'Bouton : « Oui, envoie »', 'Message avec le lien', 'https://exemple.test/recettes/pain-sans-petrir']) await expect(fiche(page)).toContainText(new RegExp(mots.replace(/[.?/]/g, '\\$&').replace(/ /g, '\\s')));
	await expect(bouton(page, 'Ouvrir la publication')).toBeVisible();
	await expect(bouton(page, 'Retirer de la liste')).toHaveCount(0);
	await capture(page, 'automations');
	await sansFauteGrave(page);
	// Lue il y a vingt minutes : pas besoin de la relire.
	expect(combien(demandes, 'lire_fewchat')).toBe(0);
	expect(erreurs).toEqual([]);
});

test('ce qui n’est pas noté se dit, et une automation notée se retire avec une annulation', async ({ page }) => {
	await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await lignes(page).nth(1).click();
	await expect(fiche(page).locator('dt', { hasText: 'Envoyée' }).locator('+ dd')).toHaveText('0 fois');
	await lignes(page).nth(2).click();
	await expect(fiche(page).locator('dt', { hasText: 'Envoyée' }).locator('+ dd')).toHaveText('pas noté');
	await bouton(page, 'Retirer de la liste').click();
	await expect(lignes(page)).toHaveCount(2);
	await expect(page.locator('.avis')).toContainText('Automation retirée de la liste');
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
});

test('vide, la page propose les deux façons ; connecter Fewchat remplit la liste', async ({ page }) => {
	const { demandes } = await banc(page);
	await expect(page.getByRole('heading', { name: 'Demander à ton IA' })).toBeVisible();
	await expect(bouton(page, 'Copier la demande')).toBeVisible();
	await capture(page, 'automations-vide');
	await sansFauteGrave(page);
	await bouton(page, 'Connecter').click();
	await page.getByRole('dialog').getByRole('button', { name: 'Connecter' }).click();
	await expect(page.getByRole('alert')).toHaveText("Écris l'adresse et le mot de passe.");
	expect(combien(demandes, 'connecter_fewchat')).toBe(0);
	await saisie(page, 'Adresse de ton Fewchat').fill(' fewchat.exemple.test ');
	await saisie(page, 'Mot de passe').fill('un mot de passe');
	await expect(saisie(page, 'Mot de passe')).toHaveAttribute('type', 'password');
	await capture(page, 'automations-connecter');
	await saisie(page, 'Mot de passe').press('Enter');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(lignes(page)).toHaveCount(2);
	await expect(page.locator('.avis')).toContainText('Fewchat connecté : 2 automations lues');
	expect(demandes.filter(({ type }) => type === 'connecter_fewchat')).toEqual([{ type: 'connecter_fewchat', adresse: 'fewchat.exemple.test', mot_de_passe: 'un mot de passe' }]);
});

test('un mot de passe refusé se dit dans la feuille, sans perdre l’adresse', async ({ page }) => {
	await banc(page, { refus: { connecter_fewchat: REFUS } });
	await bouton(page, 'Connecter').click();
	await saisie(page, 'Adresse de ton Fewchat').fill('fewchat.exemple.test');
	await saisie(page, 'Mot de passe').fill('faux');
	await saisie(page, 'Mot de passe').press('Enter');
	await expect(page.getByRole('alert')).toHaveText(REFUS.message);
	await expect(saisie(page, 'Adresse de ton Fewchat')).toHaveValue('fewchat.exemple.test');
});

test('une lecture ancienne se refait une seule fois ; en panne, la liste reste', async ({ page }) => {
	const { demandes } = await banc(page, { liste: LUES, fewchat: { ...CONNECTE, lu_le: IL_Y_A(60 * 30) }, refus: { lire_fewchat: { code: 'occupe', message: 'Fewchat ne répond pas. Réessaie dans quelques minutes.', reessayable: true } } });
	await expect(page.getByText('Fewchat ne répond pas.')).toBeVisible();
	await expect(lignes(page)).toHaveCount(2);
	await page.waitForTimeout(500);
	expect(combien(demandes, 'lire_fewchat')).toBe(1);
	await bouton(page, 'Réessayer').click();
	await expect.poll(() => combien(demandes, 'lire_fewchat')).toBe(2);
});

test('un nouveau mot de passe efface le refus de l’ancien', async ({ page }) => {
	await banc(page, { fewchat: { ...CONNECTE, lu_le: IL_Y_A(60 * 30) }, refus: { lire_fewchat: { code: 'demande_invalide', message: 'Fewchat refuse ce mot de passe.', reessayable: false } } });
	await expect(page.getByText('Fewchat refuse ce mot de passe.')).toBeVisible();
	await bouton(page, 'Changer le mot de passe').click();
	await saisie(page, 'Mot de passe').fill('le nouveau');
	await saisie(page, 'Mot de passe').press('Enter');
	await expect(lignes(page)).toHaveCount(2);
	await expect(page.getByText('Fewchat refuse ce mot de passe.')).toHaveCount(0);
});

test('notée puis disparue de Fewchat, elle le dit et ne compte plus en service', async ({ page }) => {
	const perdue = { ...NOTEE, origine: { ...NOTEE.origine, disparue: true }, contenu: { ...NOTEE.contenu, outil: 'Fewchat', etat: 'en_service' } } as typeof NOTEE;
	await banc(page, { liste: [perdue], fewchat: CONNECTE });
	await expect(lignes(page)).toContainText('Pas dans Fewchat');
	await expect(page.getByText('Aucune en service')).toBeVisible();
	await expect(bouton(page, 'Retirer de la liste')).toBeVisible();
	await capture(page, 'automations-disparue');
});

test('déconnecter Fewchat garde ce que l’IA a noté', async ({ page }) => {
	const { demandes } = await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await bouton(page, 'Remplir la liste').click();
	await expect(page.getByRole('dialog')).toContainText('Fewchat est connecté');
	await capture(page, 'automations-remplir');
	await bouton(page, 'Déconnecter').click();
	await expect(page.locator('.avis')).toContainText('Fewchat déconnecté');
	expect(combien(demandes, 'oublier_fewchat')).toBe(1);
	await expect(page.getByRole('dialog').getByRole('heading', { name: 'Connecter Fewchat' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(lignes(page)).toHaveCount(1);
});

test('sans trousseau sur l’ordinateur, seule l’IA est proposée', async ({ page }) => {
	await banc(page, { fewchat: { possible: false, adresse: null, lu_le: null } });
	await expect(page.getByRole('heading', { name: 'Demander à ton IA' })).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Connecter Fewchat' })).toHaveCount(0);
});

test('en fenêtre étroite, la fiche s’ouvre dans une feuille', async ({ page }) => {
	await page.setViewportSize({ width: 700, height: 600 });
	await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await expect(fiche(page)).toHaveCount(0);
	await capture(page, 'automations-etroit');
	await lignes(page).first().click();
	await expect(page.getByRole('dialog', { name: 'Recette du pain' })).toContainText('la.cuisine.simple');
	await capture(page, 'automations-etroit-fiche');
	await sansFauteGrave(page);
});
