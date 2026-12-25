// La musique sur les vraies commandes, du fichier de l'ordinateur à la version finale entendue sur le disque.
import { expect, type Page } from '@playwright/test';
import { ajouter, avis } from './gestesBibliotheque.ts';
import { niveauDuMorceau } from './medias.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const pied = (page: Page) => page.locator('.pied-musique');
const volume = (page: Page) => page.getByRole('slider', { name: 'Volume', exact: true });
const FINALE = 'Films/Pain/montage-finale.mp4';
const ouvrir = async (page: Page, reel: VraiBanc) => page.goto(`${reel.adresse}/#/video/${await reel.id('Pain')}?onglet=musique`);
const enregistre = async (reel: VraiBanc) => (await reel.fiche('Pain')).musique.pistes[0]?.parties[0]?.volume as number;

test('un morceau de l’ordinateur : ajouté, réglé, posé, changé, annulé, retrouvé après avoir fermé Régie', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const erreurs = suivreErreurs(page);
	await page.addInitScript(() => {
		const { start } = AudioBufferSourceNode.prototype;
		AudioBufferSourceNode.prototype.start = function (...tout) { document.documentElement.dataset.morceaux = 'joués'; return start.apply(this, tout as []); };
	});
	reel.film('Films/Pain/montage.mp4');
	reel.film('Sons/Vent du soir.m4a', 'morceau.m4a');
	const avant = reel.empreintes('Films');
	await reel.preparer('Films', 'dossier', 'Sons');

	await ajouter(page, reel, '1 musique ajoutée.');

	await ouvrir(page, reel);
	await jouer(page);
	await bouton(page, 'Ajouter « Vent du soir » à la vidéo').click();
	const depart = Number(await volume(page).inputValue());
	await volume(page).focus();
	await page.keyboard.press('ArrowRight');
	await expect.poll(() => enregistre(reel)).toBeGreaterThan(depart);
	const regle = await enregistre(reel);
	// Avant d'être posé, le morceau s'entend déjà avec la vidéo.
	await bouton(page, 'Lire').click();
	await expect(page.locator('html')).toHaveAttribute('data-morceaux', 'joués');
	await bouton(page, 'Pause').click();

	await bouton(page, 'Retour à la liste des musiques').click();
	await expect(pied(page)).toContainText('Pas encore posée sur la vidéo.');
	await pied(page).getByRole('button', { name: 'Poser la musique' }).click();
	await expect(avis(page)).toContainText('Musique posée', { timeout: 30_000 });
	await capture(page, 'reel-musique');
	await sansFauteGrave(page);
	const posee = reel.empreintes('Films');
	expect(posee).toEqual({ ...avant, [FINALE]: expect.any(String) });
	// La note du morceau s'entend dans la version finale, et le film de départ ne l'avait pas.
	expect(niveauDuMorceau(reel.chemin(FINALE))).toBeGreaterThan(-60);
	expect(niveauDuMorceau(reel.chemin('Films/Pain/montage.mp4'))).toBeLessThan(-80);
	await expect(pied(page)).toContainText('La version finale a cette musique.');

	await page.locator('.morceau [data-partie]').click();
	await volume(page).focus();
	await page.keyboard.press('ArrowLeft');
	await expect.poll(() => enregistre(reel)).toBeLessThan(regle);
	await bouton(page, 'Retour à la liste des musiques').click();
	await expect(pied(page)).toContainText('La musique a changé depuis la version finale.');
	await page.keyboard.press('ControlOrMeta+z');
	await expect(avis(page)).toContainText('Annulé : Volume');
	await expect(pied(page)).toContainText('La version finale a cette musique.');
	expect(await enregistre(reel)).toBe(regle);

	// La fenêtre se ferme avec l'appli.
	await page.goto('about:blank');
	await reel.lancer('Sons');
	await ouvrir(page, reel);
	await jouer(page);
	await expect(pied(page)).toContainText('La version finale a cette musique.');
	await page.locator('.morceau [data-partie]').click();
	await expect(volume(page)).toHaveValue(String(regle));
	expect(reel.empreintes('Films')).toEqual(posee);
	expect(erreurs).toEqual([]);
});
