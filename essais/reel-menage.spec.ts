// Le ménage contre le vrai moteur : un doublon fabriqué pour l'essai part dans la fausse corbeille du banc.
import { closeSync, copyFileSync, existsSync, ftruncateSync, openSync, readdirSync } from 'node:fs';
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

test('un doublon jeté est dans la corbeille ; celui dont une vidéo se sert n’a pas de case et reste', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4', 'lourde.mp4');
	reel.film('Films/Voyage/prise.mp4', 'lourde.mp4');
	copyFileSync(reel.chemin('Films/Voyage/prise.mp4'), reel.chemin('Films/Voyage/prise copie.mp4'));
	reel.vieillir('Films/Voyage/prise copie.mp4');
	// Un gros fichier vide de contenu : la place n'est pas prise sur le disque.
	const gros = openSync(reel.chemin('Films/Voyage/archive.zip'), 'w');
	ftruncateSync(gros, 210_000_000);
	closeSync(gros);
	reel.vieillir('Films/Voyage/archive.zip');
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/menage`);
	await bouton(page, 'Chercher les fichiers en trop').click();
	await expect(page.getByRole('group', { name: /^2 fichiers identiques/ })).toBeVisible({ timeout: 60_000 });
	await expect(page.getByRole('checkbox', { checked: true })).toHaveCount(0);
	await expect(page.getByRole('region', { name: 'Gros fichiers oubliés' }).getByRole('checkbox', { name: /^archive\.zip/ })).toBeVisible();
	await capture(page, 'reel-menage-trouves');
	await sansFauteGrave(page);
	// La vidéo « Voyage » se sert de la copie : elle n'a pas de case, l'autre seule peut partir.
	await expect(page.getByText("Gardé : la vidéo « Voyage » s'en sert")).toBeVisible();
	await expect(page.getByRole('checkbox', { name: /^prise copie\.mp4/ })).toHaveCount(0);
	await page.getByRole('checkbox', { name: /^prise\.mp4/ }).click();
	await bouton(page, 'Mettre à la corbeille').click();
	await expect(page.getByText('1 fichier dans la corbeille')).toBeVisible();
	await capture(page, 'reel-menage-jete');
	expect(readdirSync(reel.chemin('corbeille'))).toEqual(['prise.mp4']);
	expect(existsSync(reel.chemin('Films/Voyage/prise copie.mp4'))).toBe(true);
	expect(existsSync(reel.chemin('Films/Voyage/prise.mp4'))).toBe(false);
	expect(existsSync(reel.chemin('Films/Pain/montage.mp4'))).toBe(true);
	await expect(page.getByRole('checkbox', { name: /^prise/ })).toHaveCount(0);
	expect(erreurs).toEqual([]);
});
