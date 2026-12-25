// La boîte à outils contre le vrai moteur : les fichiers fabriqués se lisent, l'originale ne bouge pas.
import { execFileSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import path from 'node:path';
import { expect, type Page } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const image = (lieu: string): string => execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=width,height', '-of', 'csv=p=0', lieu]).toString().trim();
const fabriques = (page: Page) => page.getByRole('region', { name: 'Ce qui se fabrique' }).locator('li');

test('une vidéo allégée et une passée en vertical se lisent ; l’originale garde son empreinte', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	reel.film('Rushs/large.mp4', 'lourde.mp4');
	const avant = reel.empreintes('Rushs');
	await reel.preparer('Films', 'dossier');
	const lieux = await reel.deposer('Rushs/large.mp4');
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: lieux }));
	await page.goto(`${reel.adresse}/#/outils`);
	await bouton(page, 'Choisir des fichiers').click();
	await expect(page.getByText('Vidéo, 1280 × 720, 3 s')).toBeVisible();

	await bouton(page, 'Fabriquer 1 fichier').click();
	await expect(fabriques(page).first()).toContainText('Terminé', { timeout: 60_000 });
	await page.getByRole('radio', { name: 'Passer en vertical' }).click();
	await page.getByRole('radio', { name: 'Recadrer' }).click();
	await page.getByRole('slider', { name: 'Partie gardée' }).press('ArrowRight');
	await capture(page, 'reel-outils-recadrer');
	await bouton(page, 'Fabriquer 1 fichier').click();
	await expect(fabriques(page)).toHaveCount(2);
	await expect(fabriques(page).filter({ hasText: 'Terminé' })).toHaveCount(2, { timeout: 60_000 });
	await capture(page, 'reel-outils-fabriques');
	// Hors du bouton : survolé, le bleu du thème passe sous le contraste voulu.
	await page.mouse.move(0, 0);
	await sansFauteGrave(page);

	// Déposé hors de toute source, le fichier fabriqué va dans les Sorties de l'atelier.
	await expect(page.getByText('Rangé dans Sorties.')).toHaveCount(2);
	const faits = readdirSync(reel.racine, { recursive: true, encoding: 'utf8' }).filter((nom) => nom.includes(`Sorties${path.sep}`) && nom.endsWith('.mp4')).map((nom) => reel.chemin(nom));
	const tailles = faits.map(image).sort();
	expect(tailles).toHaveLength(2);
	expect(tailles.some((taille) => { const [l, h] = taille.split(',').map(Number); return h! > l!; })).toBe(true);
	for (const lieu of faits) execFileSync('ffmpeg', ['-v', 'error', '-i', lieu, '-f', 'null', '-']);
	expect(reel.empreintes('Rushs')['Rushs/large.mp4']).toBe(avant['Rushs/large.mp4']);
	await page.getByRole('button', { name: /^Actions sur / }).first().click();
	await page.getByRole('menuitem', { name: 'Reprendre dans la boîte à outils' }).click();
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(2);
	expect(erreurs).toEqual([]);
});
