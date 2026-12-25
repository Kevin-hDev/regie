// La couverture sur les vraies commandes : fabriquée deux fois, annulée deux fois, sans jamais toucher à celle de la personne.
import { expect, type Page } from '@playwright/test';
import { annuler, avis } from './gestesBibliotheque.ts';
import { media, ressemblance } from './medias.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer, lecture } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const A_ELLE = 'Films/Pain/photo du pain.jpg';
const FABRIQUEE = 'Films/Pain/montage-couverture.jpg';
const montree = async (reel: VraiBanc) => (await reel.fiche('Pain')).pieces.couverture;
async function fabriquer(page: Page): Promise<void> {
	await bouton(page, 'Fabriquer la couverture').click();
	// Le volet n'offre plus de renoncer : elle est faite. L'avis, lui, peut être celui d'avant.
	await expect(bouton(page, 'Renoncer')).toHaveCount(0, { timeout: 15_000 });
	await expect(avis(page)).toContainText('Couverture fabriquée');
}

/** L'image que montre la liste des vidéos, réduite à quelques points. La page reste la même : la fenêtre a encore les images d'avant en mémoire. */
async function dansLaListe(page: Page): Promise<string> {
	await page.evaluate(() => { location.hash = '#/videos/toutes'; });
	const image = page.getByRole('main').locator('img').first();
	await expect.poll(() => image.evaluate((vue: HTMLImageElement) => vue.complete && vue.naturalWidth > 0)).toBe(true);
	const points = await image.evaluate((vue: HTMLImageElement) => {
		const toile = Object.assign(document.createElement('canvas'), { width: 4, height: 4 });
		toile.getContext('2d')!.drawImage(vue, 0, 0, 4, 4);
		return toile.toDataURL();
	});
	await page.goBack();
	await jouer(page);
	return points;
}

test('depuis l’instant regardé, puis une image de l’ordinateur, puis deux fois « Annuler »', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	// Deux images : Régie n'en devine aucune, la personne choisit.
	reel.film(A_ELLE, 'affiche.jpg');
	reel.film('Films/Pain/four.jpg', 'affiche.jpg');
	reel.film('Images/mire.jpg', 'mire.jpg');
	const avant = reel.empreintes('Films');
	await reel.preparer('Films', 'dossier', 'Images');
	const video = `${reel.adresse}/#/video/${await reel.id('Pain')}`;

	await page.goto(`${video}?onglet=fichiers`);
	await jouer(page);
	await bouton(page, 'Actions sur photo du pain.jpg').click();
	await page.getByRole('menuitemcheckbox', { name: 'Couverture' }).click();
	await expect.poll(async () => (await montree(reel))?.choisi).toBe(true);

	await page.goto(`${video}?onglet=couverture`);
	await page.reload();
	await jouer(page);
	await page.keyboard.press('ArrowRight');
	await page.keyboard.press('ArrowRight');
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(2, 1);
	const { instant } = await lecture(page);
	await page.getByRole('button', { name: /^L.image à 0:0/ }).click();
	await fabriquer(page);
	const premiere = reel.empreintes('Films');
	expect(premiere).toEqual({ ...avant, [FABRIQUEE]: expect.any(String) });
	expect(await montree(reel)).toMatchObject({ chemin: 'Pain/montage-couverture.jpg', choisi: false });
	const film = reel.chemin('Films/Pain/montage.mp4');
	expect(ressemblance(reel.chemin(FABRIQUEE), film, instant)).toBeGreaterThan(0.93);
	expect(ressemblance(reel.chemin(FABRIQUEE), film, 0)).toBeLessThan(0.9);
	await expect(page.locator('.apercu-couverture img').last()).toBeVisible();
	await capture(page, 'reel-couverture');
	await sansFauteGrave(page);
	const enListe = await dansLaListe(page);

	await bouton(page, 'Choisir un fichier').click();
	await expect(page.locator('.apercu-couverture')).toContainText('mire.jpg');
	await fabriquer(page);
	const deuxieme = reel.empreintes('Films');
	expect(deuxieme).toEqual({ ...avant, [FABRIQUEE]: expect.any(String) });
	expect(deuxieme[FABRIQUEE]).not.toBe(premiere[FABRIQUEE]);
	expect(ressemblance(reel.chemin(FABRIQUEE), media('mire.jpg'))).toBeGreaterThan(0.93);
	// Refaite sous le même nom, elle se voit aussi dans la liste.
	expect(await dansLaListe(page)).not.toBe(enListe);

	await annuler(page);
	await expect(avis(page)).toContainText('Annulé : Couverture fabriquée');
	expect(reel.empreintes('Films')).toEqual(premiere);
	await page.keyboard.press('ControlOrMeta+z');
	await expect.poll(() => reel.empreintes('Films')).toEqual(avant);
	expect(await montree(reel)).toMatchObject({ chemin: 'Pain/photo du pain.jpg', choisi: true });
	expect(erreurs).toEqual([]);
});
