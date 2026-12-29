// Un vrai montage de trois plans, posé sur les vraies commandes, pour les essais « reel-editeur ».
import { expect, type Page } from '@playwright/test';
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import type { VraiBanc } from './vraiBanc.ts';

export const outil = (page: Page, nom: string) => page.getByRole('toolbar').getByRole('button', { name: nom, exact: true });
export const plans = (page: Page) => page.locator('.morceau.plan [data-partie]');

/** Trois plans de trois secondes : semis, arrosage, puis la photo. */
export async function ouvrirReel(page: Page, reel: VraiBanc) {
	reel.film('Films/Pain/montage.mp4');
	for (const [nom, modele] of [['a-semis.mp4', 'h264.mp4'], ['b-arrosage.mp4', 'h264.mp4'], ['c-recolte.jpg', 'mire.jpg']] as const) reel.film(`Apport/${nom}`, modele);
	await reel.preparer('Films', 'dossier', 'Apport');
	await page.goto(`${reel.adresse}/#/videos/montages`);
	await page.getByRole('button', { name: 'Nouveau montage' }).click();
	const feuille = page.getByRole('dialog', { name: 'Nouveau montage' });
	await feuille.getByRole('textbox').fill('Semis au balcon');
	await feuille.getByRole('button', { name: 'Créer' }).click();
	await expect(page).toHaveURL(/#\/montage\//);
	const video = await reel.id('Semis au balcon');
	const lire = async () => {
		const lu = await reel.agir<'lire_montage'>({ type: 'lire_montage', video });
		if (lu.type !== 'ouvert') throw new Error(`Montage ${lu.type}`);
		return lu.vu;
	};
	await page.getByRole('button', { name: 'Choisir des fichiers' }).click();
	await page.getByRole('dialog').getByRole('button', { name: /Le[s]? copier à côté de la vidéo/ }).click();
	await expect(plans(page)).toHaveCount(3);
	await expect.poll(async () => (await lire()).a_preparer, { timeout: 30_000 }).toBe(0);
	return { video, lire, ecrit: async () => (await lire()).montage };
}
/** Un montage sans ce qui change à chaque écriture. */
export const fond = ({ revision: _revision, modifie_le: _date, ...reste }: Montage) => reste;
