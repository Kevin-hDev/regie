// L'écran du montage sur les vraies commandes : d'un montage neuf aux fichiers prêts, et la musique qui passe d'une vidéo à son montage.
import { expect, type Page } from '@playwright/test';
import { ajouter } from './gestesBibliotheque.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const prets = async (reel: VraiBanc, video: string) => {
	const lu = await reel.agir<'lire_montage'>({ type: 'lire_montage', video });
	return lu.type === 'ouvert' ? { plans: lu.vu.montage.plans.length, medias: lu.vu.montage.medias.length, reste: lu.vu.a_preparer } : null;
};
const fichiers = (page: Page) => page.getByRole('list', { name: 'Fichiers du montage' }).getByRole('button');

test('« Nouveau montage » : deux vidéos et une photo d’ailleurs entrent, se préparent, et l’onglet survit à un rechargement', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	for (const [nom, modele] of [['semis.mp4', 'h264.mp4'], ['arrosage.mp4', 'h264.mp4'], ['recolte.jpg', 'mire.jpg']] as const) reel.film(`Apport/${nom}`, modele);
	const avant = reel.empreintes('Apport');
	await reel.preparer('Films', 'dossier', 'Apport');

	await page.goto(`${reel.adresse}/#/videos/montages`);
	await page.getByRole('button', { name: 'Nouveau montage' }).click();
	const feuille = page.getByRole('dialog', { name: 'Nouveau montage' });
	await feuille.getByRole('textbox').fill('Semis au balcon');
	await feuille.getByRole('button', { name: 'Créer' }).click();
	await expect(page).toHaveURL(/#\/montage\//);
	const video = await reel.id('Semis au balcon');

	await page.getByRole('button', { name: 'Choisir des fichiers' }).click();
	await page.getByRole('dialog').getByRole('button', { name: /Le[s]? copier à côté de la vidéo/ }).click();
	await expect(fichiers(page)).toHaveCount(3);
	await expect.poll(() => prets(reel, video), { timeout: 30_000 }).toEqual({ plans: 3, medias: 3, reste: 0 });
	expect(reel.empreintes('Apport')).toEqual(avant);
	await capture(page, 'reel-editeur');
	await sansFauteGrave(page);

	await page.reload();
	await expect(page.getByRole('navigation', { name: 'Onglets' }).locator('[aria-current=page]')).toContainText('Semis au balcon');
	await expect(fichiers(page)).toHaveCount(3);
	expect(erreurs).toEqual([]);
});

test('« Monter » une vidéo avec sa musique : elle passe au montage, et Cmd Z la rend', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	reel.film('Sons/Vent du soir.m4a', 'morceau.m4a');
	await reel.preparer('Films', 'dossier', 'Sons');
	await ajouter(page, reel, '1 musique ajoutée.');
	const video = await reel.id('Pain');
	const musique = async () => (await reel.fiche('Pain')).musique.pistes.length;

	await page.goto(`${reel.adresse}/#/video/${video}?onglet=musique`);
	await jouer(page);
	await bouton(page, 'Ajouter « Vent du soir » à la vidéo').click();
	await expect.poll(musique).toBe(1);
	await bouton(page, 'Monter').click();
	await expect(page).toHaveURL(/#\/montage\//);
	await expect.poll(() => prets(reel, video), { timeout: 30_000 }).toEqual({ plans: 1, medias: 2, reste: 0 });

	await page.goto(`${reel.adresse}/#/video/${video}?onglet=musique`);
	await expect(page.getByText('La musique de cette vidéo se règle dans son montage.')).toBeVisible();
	await page.keyboard.press('ControlOrMeta+z');
	await expect.poll(musique).toBe(1);
	await expect(page.getByText('La musique de cette vidéo se règle dans son montage.')).toBeHidden();
	await expect(bouton(page, 'Monter')).toBeVisible();
	expect(erreurs).toEqual([]);
});
