// Premier lancement sur les vraies commandes : un dossier de sous-dossiers, puis des fichiers en vrac.
import { readdirSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const bouton = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const lignes = (page: Page) => page.locator('.ligne-video');
/** Une affiche fabriquée par Régie et réellement affichée, pas une image cassée. */
const affichees = (page: Page) => page.locator('.ligne-video img').evaluateAll((images) => images.filter((image) => (image as HTMLImageElement).naturalWidth > 0).length);

test('des sous-dossiers : choisir, corriger, ajouter, voir affiches et durées', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	for (const nom of ['Pain au levain', 'Tour de magie', 'Jardin']) {
		reel.film(`Films/${nom}/montage.mp4`);
		reel.texte(`Films/${nom}/script.txt`, `Le texte de ${nom}.`);
	}
	reel.film('Films/Jardin/couverture.jpg', 'affiche.jpg');
	const avant = reel.empreintes('Films');
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Bienvenue dans Régie');
	await capture(page, 'reel-lancement-1');
	await sansFauteGrave(page);
	await bouton(page, 'Choisir mon dossier de vidéos').click();
	await expect(page.getByRole('heading', { name: '3 vidéos trouvées' })).toBeVisible();
	await expect(page.getByRole('radio', { name: 'Un dossier par vidéo' })).toHaveAttribute('aria-checked', 'true');
	await capture(page, 'reel-lancement-2');
	await expect(page.locator('.trouvees li', { hasText: 'Jardin' })).toContainText('Vidéo à regarder : montage.mp4 · Couverture : couverture.jpg');
	await sansFauteGrave(page);
	// Corriger la proposition, puis revenir : l'examen suit chaque choix.
	await page.getByRole('radio', { name: 'Un fichier par vidéo' }).click();
	await expect(page.locator('.trouvees')).toContainText('montage');
	await page.getByRole('radio', { name: 'Un dossier par vidéo' }).click();
	await expect(page.locator('.trouvees')).toContainText('Pain au levain');
	await bouton(page, 'Continuer').click();
	await expect(page.getByText('Le dossier de Régie', { exact: true })).toBeVisible();
	await capture(page, 'reel-lancement-3');
	await sansFauteGrave(page);
	await bouton(page, 'Commencer').click();
	await expect(lignes(page)).toHaveCount(3);
	await expect(lignes(page).first()).toContainText('3 s');
	await expect.poll(() => affichees(page), { timeout: 15_000 }).toBe(3);
	await capture(page, 'reel-a-trier');
	await sansFauteGrave(page);
	expect(reel.empreintes('Films')).toEqual(avant);
	expect(erreurs).toEqual([]);
});

test('des fichiers en vrac, aux noms difficiles, ajoutés puis gardés après une fermeture', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const noms = ['Été à la mer'.normalize('NFD'), "L'œuf d'Adèle", 'Fusée 🚀 et 👩‍🍳', `Très ${'long '.repeat(40)}nom`];
	for (const nom of noms) reel.film(`Vrac/${nom}.mp4`);
	reel.film('Vrac/Lac.webm', 'vertical.webm');
	const avant = reel.empreintes('Vrac');
	await reel.lancer('Vrac');
	await page.goto(reel.adresse);
	await bouton(page, 'Choisir mon dossier de vidéos').click();
	await expect(page.getByRole('heading', { name: '5 vidéos trouvées' })).toBeVisible();
	await expect(page.getByRole('radio', { name: 'Un fichier par vidéo' })).toHaveAttribute('aria-checked', 'true');
	await capture(page, 'reel-vrac-2');
	await bouton(page, 'Continuer').click();
	await bouton(page, 'Commencer').click();
	await expect(lignes(page)).toHaveCount(5);
	for (const nom of [...noms.slice(0, 3), 'Lac']) await expect(lignes(page).filter({ hasText: nom.normalize('NFC') })).toHaveCount(1);
	await expect.poll(() => affichees(page), { timeout: 15_000 }).toBe(5);
	await capture(page, 'reel-vrac-a-trier');
	await sansFauteGrave(page);
	// Taper « été » au clavier donne la forme composée, le fichier porte la forme décomposée.
	await page.getByRole('textbox', { name: 'Rechercher une vidéo' }).fill('été');
	await expect(lignes(page)).toHaveCount(1);
	expect(erreurs).toEqual([]);
	// La page d'abord : sinon elle verrait son banc s'arrêter.
	await page.goto('about:blank');
	await reel.lancer('Vrac');
	await page.goto(`${reel.adresse}/#/videos/toutes`);
	await expect(lignes(page)).toHaveCount(5);
	expect(reel.empreintes('Vrac')).toEqual(avant);
	expect(erreurs).toEqual([]);
});

test('partir de zéro : créer une vidéo, et trouver ses dossiers sur le disque', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await bouton(page, 'Je pars de zéro').click();
	await bouton(page, 'Commencer').click();
	await expect(page.getByRole('main')).toContainText("Aucune vidéo pour l'instant");
	await capture(page, 'reel-zero-accueil');
	await sansFauteGrave(page);
	await bouton(page, 'Nouvelle vidéo').click();
	await page.getByRole('textbox', { name: 'Titre de la vidéo' }).fill('Le pain : première fournée');
	await capture(page, 'reel-zero-nouvelle');
	await bouton(page, 'Créer la vidéo').click();
	await expect(page).toHaveURL(/onglet=script$/);
	await page.goto(`${reel.adresse}/#/videos/finir`);
	await expect(lignes(page)).toHaveCount(1);
	await expect(lignes(page)).toContainText('Le pain : première fournée');
	await capture(page, 'reel-zero-videos');
	const visibles = (relatif: string) => readdirSync(reel.chemin(`perso/Régie/${relatif}`)).map((nom) => nom.normalize('NFC')).filter((nom) => !nom.startsWith('.')).sort();
	expect(visibles('')).toEqual(['Bibliothèque', 'Données de Régie', 'Mes vidéos']);
	expect(visibles('Bibliothèque')).toEqual(['Bruitages', 'Images', 'Musiques', 'Voix']);
	const [sienne, ...autres] = visibles('Mes vidéos');
	expect(autres).toEqual([]);
	expect(visibles(`Mes vidéos/${sienne}`)).toEqual(['1 Script', '2 Images', '3 Clips', '4 Voix et sons', '5 Montage', '6 Publication']);
	expect(erreurs).toEqual([]);
});

test('un dossier de Régie abîmé : en choisir un autre, sans toucher au premier', async ({ page, reel }) => {
	reel.film('Films/Pain/montage.mp4');
	await reel.preparer('Films', 'dossier');
	reel.texte('perso/Régie/Données de Régie/atelier.json', '{ "version": 1, "listes": [');
	const abime = reel.empreintes('perso/Régie');
	// D'abord un dossier où la place de Régie est prise par autre chose, puis un dossier libre.
	reel.texte('Films/Régie/notes.txt', 'à moi');
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await expect(page.getByText("Le fichier principal du dossier de Régie est illisible")).toBeVisible();
	await expect(bouton(page, 'Réessayer')).toBeVisible();
	await bouton(page, 'Choisir un autre dossier').click();
	await expect(page.getByRole('alert')).toContainText('Ce dossier contient déjà autre chose');
	await capture(page, 'reel-abime');
	await sansFauteGrave(page);
	await page.goto('about:blank');
	await reel.lancer('Libre');
	await page.goto(reel.adresse);
	await bouton(page, 'Choisir un autre dossier').press('Enter');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Accueil');
	await expect(page.locator('main:focus, main :focus')).toHaveCount(1);
	expect((await reel.agir<'demarrage'>({ type: 'demarrage' })).atelier?.lieu).toBe(reel.chemin('Libre'));
	expect(reel.empreintes('perso/Régie')).toEqual(abime);
});
