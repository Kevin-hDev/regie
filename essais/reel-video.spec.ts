// Une vidéo sur les vraies commandes : la lire, y poser un retour, préparer sa copie de lecture.
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer, lecture } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

test('un retour posé à une seconde précise, marqué fait, puis annulé', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.webm', 'vertical.webm');
	reel.texte('Films/Pain/script.txt', 'On pétrit.');
	const avant = reel.empreintes('Films');
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/video/${await reel.id('Pain')}`);
	await jouer(page);
	await page.keyboard.press('Space');
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(0.5);
	await page.keyboard.press('Space');
	await page.keyboard.press('Home');
	for (let pas = 0; pas < 4; pas += 1) await page.keyboard.press('ArrowRight');
	await expect.poll(async () => Math.abs((await lecture(page)).instant - 4)).toBeLessThan(0.02);
	await page.keyboard.press('r');
	await page.keyboard.type('Couper le silence.');
	await page.keyboard.press('Enter');
	await expect(page.locator('.regle .repere')).toHaveAccessibleName(/Retour à 0:04\s*:\s*Couper le silence/);
	expect((await reel.fiche('Pain')).retours).toMatchObject([{ instant_s: 4, texte: 'Couper le silence.', etat: 'ouvert', par: 'utilisateur' }]);
	await expect(page.locator('.piste.image img').first()).toBeVisible({ timeout: 15_000 });
	await capture(page, 'reel-video');
	await sansFauteGrave(page);
	await bouton(page, 'Marquer comme fait').click();
	await expect(page.locator('.avis')).toContainText('Retour marqué comme fait');
	await expect.poll(async () => (await reel.fiche('Pain')).retours[0]!.etat).toBe('fait');
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect(bouton(page, 'Marquer comme fait')).toBeVisible();
	expect((await reel.fiche('Pain')).retours[0]!.etat).toBe('ouvert');
	await page.goto(`${reel.adresse}/#/retours`);
	await expect(page.getByText('Couper le silence.')).toBeVisible();
	await capture(page, 'reel-retours');
	await sansFauteGrave(page);
	expect(reel.empreintes('Films')).toEqual(avant);
	expect(erreurs).toEqual([]);
});

test('la correction commencée d’un retour qu’on retire devient un nouveau retour, sans rien perdre', async ({ page, reel }) => {
	reel.film('Films/Pain/montage.webm', 'vertical.webm');
	await reel.preparer('Films', 'dossier');
	const video = await reel.id('Pain');
	await reel.agir<'ajouter_retour'>({ type: 'ajouter_retour', video, instant_s: 1, texte: 'Premier.', point: null });
	await page.goto(`${reel.adresse}/#/video/${video}?onglet=retours`);
	await jouer(page);
	const choisir = async (nom: string) => {
		await page.getByRole('button', { name: 'Actions sur ce retour' }).click();
		await page.getByRole('menuitem', { name: nom }).click();
	};
	await choisir('Modifier le texte');
	await page.keyboard.type(' Avec une précision.');
	await page.keyboard.press('Escape');
	await choisir('Retirer');
	await expect(page.locator('.avis')).toContainText('Retour retiré');
	await bouton(page, 'Reprendre ton retour à 0:01,0').click();
	await expect(page.getByRole('heading', { name: 'Ton retour à 0:01,0' })).toBeVisible();
	await expect(page.getByRole('textbox', { name: /Ce qu.il faut changer/ })).toHaveValue('Premier. Avec une précision.');
	// Le texte est repris, pas effacé : l'avis ne dit pas le contraire.
	await expect(page.locator('.avis')).not.toContainText('Texte effacé');
	await page.keyboard.press('Enter');
	await expect.poll(async () => (await reel.fiche('Pain')).retours).toMatchObject([{ instant_s: 1, texte: 'Premier. Avec une précision.', etat: 'ouvert' }]);
});

test('un fichier que le navigateur refuse : la copie se prépare, puis se lit ; un H.264 se lit tel quel', async ({ page, reel }) => {
	reel.film('Films/Jardin/montage.mp4');
	reel.film('Films/Camera/brut.mov', 'prores.mov');
	const avant = reel.empreintes('Films');
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/video/${await reel.id('Jardin')}`);
	await jouer(page);
	await page.goto(`${reel.adresse}/#/video/${await reel.id('Camera')}`);
	await expect(page.getByText('Ce fichier ne se lit pas ici.')).toBeVisible();
	await capture(page, 'reel-illisible');
	await sansFauteGrave(page);
	await bouton(page, 'Préparer une copie de lecture').click();
	await expect(bouton(page, 'Lire')).toBeVisible({ timeout: 15_000 });
	await jouer(page);
	expect(await page.evaluate(() => document.querySelector('video')!.videoWidth)).toBe(360);
	await page.keyboard.press('Space');
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(0.5);
	await capture(page, 'reel-copie-lue');
	expect(reel.empreintes('Films')).toEqual(avant);
	// Revenir sur la vidéo : la copie est déjà faite.
	await page.reload();
	await expect(bouton(page, 'Préparer une copie de lecture')).toBeVisible();
	await bouton(page, 'Préparer une copie de lecture').click();
	await expect(bouton(page, 'Lire')).toBeVisible();
	// Exporté à nouveau sous le même nom : la copie de l'ancien film ne reste pas à sa place.
	const duree = () => page.evaluate(() => document.querySelector('video')?.duration ?? 0);
	await expect.poll(duree).toBeCloseTo(2, 0);
	reel.film('Films/Camera/brut.mov');
	await reel.agir<'relire_sources'>({ type: 'relire_sources' });
	await expect.poll(duree).toBeCloseTo(3, 0);
});
