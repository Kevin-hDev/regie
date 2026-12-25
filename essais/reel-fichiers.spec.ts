// La vie des fichiers sur le vrai disque : renommés, débranchés, retirés, déposés. Régie n'en change aucun.
import { existsSync, renameSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const avis = (page: Page) => page.locator('.avis');
const ligne = (page: Page, titre: string) => page.locator('.ligne-video', { hasText: titre });
const contenus = (empreintes: Record<string, string>) => Object.values(empreintes).sort();

test('un fichier renommé se retrouve, un dossier débranché aussi, avec les retours', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	reel.film('Films/Jardin/montage.mp4');
	const avant = reel.empreintes('Films');
	await reel.preparer('Films', 'dossier', 'Disque/Films');
	const pain = await reel.id('Pain');
	await reel.agir<'ajouter_retour'>({ type: 'ajouter_retour', video: pain, instant_s: 1, texte: 'À garder.', point: null });

	renameSync(reel.chemin('Films/Pain/montage.mp4'), reel.chemin('Films/Pain/pain, version 2.mp4'));
	await page.goto(`${reel.adresse}/#/reglages`);
	await bouton(page, 'Relire maintenant').click();
	await expect(avis(page)).toContainText('1 fichier retrouvé');
	await page.goto(`${reel.adresse}/#/video/${pain}?onglet=fichiers`);
	await jouer(page);
	await expect(page.getByText('pain, version 2.mp4').first()).toBeVisible();
	await capture(page, 'reel-fichiers');
	await sansFauteGrave(page);

	// Le disque s'en va.
	renameSync(reel.chemin('Films'), reel.chemin('Disque/Films'));
	await page.goto(`${reel.adresse}/#/reglages`);
	await bouton(page, 'Relire maintenant').click();
	await expect(avis(page)).toContainText('1 dossier absent');
	await expect(page.getByText('Absent de cet ordinateur')).toBeVisible();
	await capture(page, 'reel-reglages-absent');
	await sansFauteGrave(page);
	await page.goto(`${reel.adresse}/#/videos/toutes`);
	await expect(ligne(page, 'Pain')).toContainText('Dossier absent');
	await capture(page, 'reel-toutes-absent');
	await page.goto(`${reel.adresse}/#/video/${pain}`);
	await expect(page.getByText("Son dossier n'est pas accessible.").first()).toBeVisible();
	await capture(page, 'reel-video-absente');
	await sansFauteGrave(page);

	// On montre à Régie où il est passé.
	await page.goto(`${reel.adresse}/#/reglages`);
	await bouton(page, 'Le retrouver').click();
	await expect(page.getByText('Absent de cet ordinateur')).toHaveCount(0);
	await page.goto(`${reel.adresse}/#/video/${pain}`);
	await jouer(page);
	await expect(page.getByText('À garder.')).toBeVisible();
	expect(contenus(reel.empreintes('Disque/Films'))).toEqual(contenus(avant));
	expect(erreurs).toEqual([]);
});

test('une vidéo retirée de Régie revient avec « Annuler », ses fichiers n’ont pas bougé', async ({ page, reel }) => {
	for (const nom of ['Pain', 'Jardin']) reel.film(`Films/${nom}/montage.mp4`);
	const avant = reel.empreintes('Films');
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/videos/toutes`);
	await ligne(page, 'Pain').click();
	await page.getByRole('complementary', { name: 'Vidéo choisie' }).getByRole('button', { name: /Étape/ }).click();
	await page.getByRole('menuitem', { name: 'Retirer de Régie (les fichiers restent)' }).click();
	await expect(ligne(page, 'Pain')).toHaveCount(0);
	expect(reel.empreintes('Films')).toEqual(avant);
	await capture(page, 'reel-retiree');
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(ligne(page, 'Pain')).toBeVisible();
	expect(reel.empreintes('Films')).toEqual(avant);
});

test('un fichier d’ailleurs déposé : le copier, ou ajouter son dossier ; un fichier connu ouvre sa vidéo', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	reel.film('Bureau/essai.mp4');
	reel.film('Bureau/autre.mp4');
	const avant = { ...reel.empreintes('Films'), ...reel.empreintes('Bureau') };
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/videos/toutes`);
	await expect(ligne(page, 'Pain')).toBeVisible();
	const feuille = page.getByRole('dialog', { name: 'Fichiers déposés' });
	await reel.deposer('Bureau/essai.mp4');
	await expect(feuille).toContainText('essai.mp4');
	await capture(page, 'reel-depot');
	await sansFauteGrave(page);
	// Fenêtre étroite : les deux réponses restent entières.
	await page.setViewportSize({ width: 390, height: 800 });
	for (const nom of ['Ajouter son dossier', 'Copier dans le dossier de Régie']) {
		const [cadre, bord] = [(await feuille.getByRole('button', { name: nom }).boundingBox())!, (await feuille.boundingBox())!];
		expect(cadre.x).toBeGreaterThanOrEqual(bord.x);
	}
	await page.setViewportSize({ width: 1280, height: 800 });
	await feuille.getByRole('button', { name: 'Copier dans le dossier de Régie' }).click();
	await expect(avis(page)).toContainText('1 vidéo ajoutée');
	await expect(ligne(page, 'essai')).toHaveCount(1);
	const { propose } = await reel.agir<'demarrage'>({ type: 'demarrage' });
	expect(existsSync(propose)).toBe(true);

	await reel.deposer('Bureau/autre.mp4');
	await expect(feuille).toContainText('autre.mp4');
	await feuille.getByRole('button', { name: 'Ajouter son dossier' }).click();
	const ajout = page.getByRole('dialog', { name: 'Ajouter ce dossier' });
	await expect(ajout.getByRole('heading', { name: '2 vidéos trouvées' })).toBeVisible();
	await capture(page, 'reel-depot-dossier');
	await sansFauteGrave(page);
	await ajout.getByRole('button', { name: 'Ajouter ce dossier' }).click();
	await expect(ajout).toHaveCount(0);
	await expect(ligne(page, 'autre')).toHaveCount(1);
	await expect(page.locator('.ligne-video')).toHaveCount(4);

	await reel.deposer('Films/Pain/montage.mp4');
	await expect(page.getByRole('heading', { level: 1, name: 'Pain' })).toBeVisible();
	expect({ ...reel.empreintes('Films'), ...reel.empreintes('Bureau') }).toEqual(avant);
	expect(erreurs).toEqual([]);
});
