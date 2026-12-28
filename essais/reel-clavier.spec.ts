// Sans souris, sur les vraies commandes : du premier lancement à un retour posé, et le clavier ne se perd jamais.
import { expect } from '@playwright/test';
import { auClavier, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, lecture } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

test('premier lancement, une vidéo, un retour : tout au clavier', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.webm', 'vertical.webm');
	reel.film('Films/Jardin/montage.webm', 'vertical.webm');
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await auClavier(page, 'Choisir mon dossier de vidéos');
	await expect(page.getByRole('heading', { name: '2 vidéos trouvées' })).toBeVisible();
	await auClavier(page, 'Continuer');
	await auClavier(page, 'Commencer');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('À trier');
	const pain = page.getByRole('option', { name: /Pain/ });
	await expect(pain).toBeVisible();
	await expect(page.getByRole('option').first()).toBeFocused();
	if (!(await pain.evaluate((ligne) => ligne === document.activeElement))) await page.keyboard.press('ArrowDown');
	await expect(pain).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Pain');
	await expect(bouton(page, 'Lire')).toBeEnabled();
	await page.keyboard.press('Space');
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(1);
	await page.keyboard.press('r');
	const saisie = page.getByRole('textbox', { name: /Ce qu.il faut changer/ });
	await expect(saisie).toBeFocused();
	const { instant } = await lecture(page);
	await page.keyboard.type('Couper avant cette phrase.');
	await page.keyboard.press('ControlOrMeta+Enter');
	await expect(bouton(page, 'Écrire un retour ici')).toBeFocused();
	await expect.poll(async () => (await reel.fiche('Pain')).retours).toMatchObject([{ texte: 'Couper avant cette phrase.', etat: 'ouvert' }]);
	expect(Math.abs((await reel.fiche('Pain')).retours[0].instant_s - instant)).toBeLessThan(0.1);
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('ce qui disparaît sous le clavier le passe à son voisin', async ({ page, reel }) => {
	reel.film('Films/Pain/montage.mp4');
	await reel.preparer('Films', 'dossier');
	const video = await reel.id('Pain');
	for (const [instant_s, texte] of [[0.5, 'Premier.'], [1, 'Deuxième.'], [2, 'Troisième.']] as const) await reel.agir<'ajouter_retour'>({ type: 'ajouter_retour', video, instant_s, texte, point: null });
	await page.goto(`${reel.adresse}/#/video/${video}`);
	const retour = (texte: string) => page.locator('.volet-retours li', { hasText: texte });
	const actions = (texte: string) => retour(texte).getByRole('button', { name: 'Actions sur ce retour' });
	// Retiré depuis son menu : le suivant.
	await actions('Deuxième').press('Enter');
	await expect(page.getByRole('menuitem', { name: 'Modifier le texte' })).toBeFocused();
	await page.keyboard.press('End');
	await page.keyboard.press('Enter');
	await expect(retour('Deuxième')).toHaveCount(0);
	await expect(actions('Troisième')).toBeFocused();
	// Marqué fait : le bouton s'en va, le clavier reste sur ce retour.
	await retour('Troisième').getByRole('button', { name: 'Marquer comme fait' }).press('Enter');
	await expect(actions('Troisième')).toBeFocused();

	await page.goto(`${reel.adresse}/#/reglages/videos`);
	const retirer = (etape: string) => bouton(page, `Retirer l'étape ${etape}`);
	const nomEtape = (rang: number) => page.getByRole('textbox', { name: `Nom de l'étape ${rang}`, exact: true });
	await retirer('Finition').press('Enter');
	await expect(retirer('Finition')).toHaveCount(0);
	await expect(nomEtape(4)).toBeFocused();
	await expect(nomEtape(4)).toHaveValue('Prête');
	await retirer('Prête').press('Enter');
	await expect(retirer('Prête')).toHaveCount(0);
	await expect(nomEtape(3)).toBeFocused();
	await bouton(page, 'Ajouter une liste').click();
	await bouton(page, 'Retirer la liste Nouvelle liste').press('Enter');
	await expect(bouton(page, 'Retirer la liste Nouvelle liste')).toHaveCount(0);
	await expect(page.getByRole('group', { name: 'Vidéo courte' }).locator(':focus')).toHaveCount(1);
	await page.goto(`${reel.adresse}/#/reglages/dossiers`);
	await bouton(page, 'Retirer Films de Régie').press('Enter');
	await expect(bouton(page, 'Retirer Films de Régie')).toHaveCount(0);
	await expect(page.getByRole('region', { name: 'Mes dossiers de vidéos' }).locator(':focus')).toHaveCount(1);
	await page.goto(`${reel.adresse}/#/reglages/version`);
	const annuler = page.getByRole('region', { name: 'Historique' }).getByRole('button', { name: /^Annuler.*Dossier de vidéos retiré/ });
	await annuler.press('Enter');
	await expect(annuler).toHaveCount(0);
	const retablir = page.getByRole('region', { name: 'Historique' }).getByRole('button', { name: /^Rétablir.*Dossier de vidéos retiré/ });
	await expect(retablir).toBeFocused();
	await expect(page.getByRole('region', { name: 'Historique' }).getByRole('listitem').first()).toContainText('annulée');
	await page.goto(`${reel.adresse}/#/reglages/dossiers`);
	await expect(bouton(page, 'Retirer Films de Régie')).toHaveCount(1);
});

test('classer au clavier : la vidéo s’en va, le clavier reste dans la liste', async ({ page, reel }) => {
	for (const nom of ['Pain', 'Jardin', 'Lac', 'Vélo']) reel.film(`Films/${nom}/montage.mp4`);
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/videos/a-trier`);
	const lignes = page.getByRole('main').getByRole('option');
	const dansLaListe = page.getByRole('main').locator('[role="option"]:focus');
	await expect(lignes).toHaveCount(4);
	// Depuis l'aperçu.
	await lignes.first().click();
	await page.getByRole('complementary', { name: 'Vidéo choisie' }).getByRole('button', { name: 'Déjà en ligne' }).press('Enter');
	await expect(lignes).toHaveCount(3);
	await expect(dansLaListe).toHaveCount(1);
	// La suivante a pris sa place : on trie d'un trait.
	await expect(page.locator('[role="option"][aria-current="true"]')).toHaveAttribute('data-rang', '0');
	// Depuis le bandeau, pour plusieurs vidéos.
	const classer = page.getByRole('toolbar', { name: 'Actions' });
	await lignes.first().click();
	await lignes.nth(1).click({ modifiers: ['ControlOrMeta'] });
	await classer.getByRole('button', { name: 'Retirer de Régie' }).press('Enter');
	await expect(lignes).toHaveCount(1);
	await expect(dansLaListe).toHaveCount(1);
	// Tout le lot : plus de liste, le clavier va au contenu de l'écran.
	await page.getByRole('checkbox', { name: 'Tout choisir' }).press('Space');
	await classer.getByRole('button', { name: 'Déjà en ligne' }).press('Enter');
	await expect(page.getByText('Rien à trier')).toBeVisible();
	await expect(page.locator('main:focus')).toHaveCount(1);
});
