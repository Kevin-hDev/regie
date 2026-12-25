// Le script d'une vidéo sur le vrai disque : l'écrire, le relire, et ne rien écraser de ce qui a changé ailleurs.
import { readFileSync, writeFileSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const SCRIPT = 'Films/Pain/script.txt';
const zone = (page: Page) => page.getByRole('textbox', { name: 'Contenu de script.txt' });
const etatDit = (page: Page) => page.locator('.barre-texte [role="status"]');

test('un script s’écrit, se relit après rechargement, et montre les deux versions s’il change ailleurs', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	reel.texte(SCRIPT, 'Bonjour à tous.\n');
	const avant = reel.empreintes('Films');
	const surLeDisque = () => readFileSync(reel.chemin(SCRIPT), 'utf8');
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/video/${await reel.id('Pain')}?onglet=script`);
	await expect(zone(page)).toHaveValue('Bonjour à tous.\n');
	await zone(page).fill('Bonjour à tous.\nOn pétrit l’été 🍞.\n');
	await expect(etatDit(page)).toHaveText('Enregistré');
	expect(surLeDisque()).toBe('Bonjour à tous.\nOn pétrit l’été 🍞.\n');
	await page.reload();
	await expect(zone(page)).toHaveValue('Bonjour à tous.\nOn pétrit l’été 🍞.\n');
	await capture(page, 'reel-script');
	await sansFauteGrave(page);

	// Un autre programme écrit pendant que la personne tape.
	await zone(page).press('End');
	await zone(page).pressSequentially('Ma phrase. ');
	writeFileSync(reel.chemin(SCRIPT), 'Écrit ailleurs.\n');
	await expect(page.getByRole('region', { name: 'Ta version' })).toContainText('Ma phrase.');
	await expect(page.getByRole('region', { name: 'La version du disque' })).toContainText('Écrit ailleurs.');
	expect(surLeDisque()).toBe('Écrit ailleurs.\n');
	await capture(page, 'reel-script-conflit');
	await sansFauteGrave(page);
	await bouton(page, 'Garder la mienne').click();
	await expect.poll(surLeDisque).toContain('Ma phrase.');

	// La première version et celle d'ailleurs sont gardées.
	await page.getByRole('button', { name: 'Versions gardées' }).click();
	await expect(page.getByRole('menuitem', { name: /Version du/ })).not.toHaveCount(0);
	await capture(page, 'reel-script-versions');
	const apres = reel.empreintes('Films');
	expect(Object.keys(apres)).toEqual(Object.keys(avant));
	expect(Object.keys(apres).filter((nom) => apres[nom] !== avant[nom])).toEqual([SCRIPT]);
	expect(erreurs).toEqual([]);
});
