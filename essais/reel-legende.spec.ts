// La légende sur les vraies commandes : écrite dans son fichier, avec les crédits du moteur, et retrouvée après avoir fermé Régie.
import { readFileSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';
import { ajouter, avis, choisir, noter, noterLicence } from './gestesBibliotheque.ts';
import { credit } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const LEGENDE = 'Films/Pain/legende.txt';
const TEXTE = 'Un pain sans pétrir.\nEt sans machine.';
const CREDIT = credit('Vent du soir', 'Alba Fictive', 'https://exemple.test/vent');
/** Écrite par la personne, avec l'espace insécable que le français met devant deux points. */
const A_ELLE = 'Pluie fine\u00a0: merci à  Noé';
const saisie = (page: Page) => page.getByRole('textbox', { name: 'Contenu de legende.txt' });
const enregistre = (page: Page) => expect(page.locator('.barre-texte [role="status"]')).toHaveText('Enregistré');

test('écrite, avec les crédits d’un geste, puis retrouvée telle quelle', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	for (const nom of ['Vent du soir', 'Pluie fine']) reel.film(`Sons/${nom}.m4a`, 'morceau.m4a');
	const avant = reel.empreintes('Films');
	const lue = () => readFileSync(reel.chemin(LEGENDE), 'utf8');
	await reel.preparer('Films', 'dossier', 'Sons');
	await ajouter(page, reel, '2 musiques ajoutées.');
	await choisir(page, 'Vent du soir');
	await noter(page, 'Auteur', 'Alba Fictive');
	await noter(page, 'Source', 'https://exemple.test/vent');
	await noterLicence(page, 'Creative Commons BY');
	await choisir(page, 'Pluie fine');
	await noter(page, 'Crédit', A_ELLE);
	const id = await reel.id('Pain');
	const video = () => `${reel.adresse}/#/video/${id}`;
	await page.goto(`${video()}?onglet=musique`);
	await jouer(page);
	for (const nom of ['Vent du soir', 'Pluie fine']) {
		await bouton(page, `Ajouter « ${nom} » à la vidéo`).click();
		await bouton(page, 'Retour à la liste des musiques').click();
	}
	await expect.poll(async () => (await reel.agir<'video'>({ type: 'video', video: id })).musique.credits.toSorted()).toEqual([A_ELLE, CREDIT].toSorted());
	const { credits } = (await reel.agir<'video'>({ type: 'video', video: id })).musique;

	await page.goto(`${video()}?onglet=legende`);
	await bouton(page, 'Écrire la légende').click();
	await saisie(page).fill(TEXTE);
	await bouton(page, 'Ajouter les crédits').click();
	await expect(avis(page)).toContainText('Crédits ajoutés');
	await enregistre(page);
	const attendue = `${TEXTE}\n\n${credits.join('\n')}`;
	await expect.poll(lue).toBe(attendue);
	await capture(page, 'reel-legende');
	await sansFauteGrave(page);
	await bouton(page, 'Ajouter les crédits').click();
	await expect(avis(page)).toContainText('Les crédits de la musique y sont.');

	// Une légende à elle pour un réseau : gardée par Régie, avec les mêmes crédits.
	await page.getByRole('button', { name: /^Légende ouverte/ }).click();
	await page.getByRole('menuitemradio', { name: 'TikTok' }).click();
	await page.getByRole('textbox', { name: 'Légende de TikTok' }).fill('Tu connaissais ?');
	await bouton(page, 'Ajouter les crédits').click();
	await enregistre(page);
	await expect.poll(async () => (await reel.fiche('Pain')).legendes.tiktok).toBe(`Tu connaissais ?\n\n${credits.join('\n')}`);

	await page.goto('about:blank');
	await reel.lancer('Sons');
	await page.goto(`${video()}?onglet=legende`);
	await expect(saisie(page)).toHaveValue(attendue);
	await page.getByRole('button', { name: /^Légende ouverte/ }).click();
	await page.getByRole('menuitemradio', { name: 'TikTok, la sienne' }).click();
	await expect(page.getByRole('textbox', { name: 'Légende de TikTok' })).toHaveValue(`Tu connaissais ?\n\n${credits.join('\n')}`);
	expect(lue()).toBe(attendue);
	expect(reel.empreintes('Films')).toEqual({ ...avant, [LEGENDE]: expect.any(String) });
	expect(erreurs).toEqual([]);
});
