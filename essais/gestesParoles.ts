// Les gestes des paroles sur les vraies commandes, faits à l'écran comme une personne.
import { expect, type Page } from '@playwright/test';
import { poserEcoute } from './fauxEcoute.ts';
import { ouvrir } from './gestesControle.ts';
import { lignes, volet } from './parolesDonnees.ts';
import { bouton } from './videoDonnees.ts';
import type { VraiBanc } from './vraiBanc.ts';

export const PHRASES_DITES = ['Bonjour à tous.', 'On plante des radis.'];
/** Où partent les sous-titres : le dossier que rend « Choisir un dossier ». */
export const SORTIES = 'Sorties';

export const saisie = (page: Page) => page.getByRole('textbox', { name: 'Ce qui est dit ici' });
export const dites = (page: Page) => expect(lignes(page).locator('p'));
export const arreter = (page: Page) => volet(page).locator('.bouton', { hasText: 'Arrêter' });
export const annuler = (page: Page, avis: string) => page.locator('.avis', { hasText: avis }).getByRole('button', { name: 'Annuler' }).click();

/** La vidéo « Potager » ouverte sur ses paroles, les faux programmes posés avant que Régie se lance. */
export async function potager(page: Page, reel: VraiBanc, { modele = true, recette = 'h264.mp4' } = {}) {
	const ecoute = poserEcoute(reel, { modele });
	reel.film('Films/Potager/montage.mp4', recette);
	await reel.preparer('Films', 'dossier', SORTIES);
	const video = await reel.id('Potager');
	await ouvrir(page, reel, video, 'paroles');
	return { ecoute, video };
}

export async function ecouter(page: Page): Promise<void> {
	await bouton(page, 'Écouter la vidéo').click();
	await dites(page).toHaveText(PHRASES_DITES);
}

export async function corriger(page: Page, rang: number, texte: string): Promise<void> {
	await lignes(page).nth(rang).getByRole('button', { name: /^Corriger la phrase/ }).click();
	await saisie(page).fill(texte);
	await saisie(page).press('Enter');
	await expect(saisie(page)).toHaveCount(0);
}

/** Fermer Régie, puis la rouvrir sur les paroles. La page d'abord : sinon elle verrait son banc s'arrêter. */
export async function rouvrir(page: Page, reel: VraiBanc, video: string): Promise<void> {
	await page.goto('about:blank');
	await reel.lancer(SORTIES);
	await ouvrir(page, reel, video, 'paroles');
}

/** Tous les boutons qu'a montrés le volet depuis, même un instant. */
export async function noterBoutons(page: Page): Promise<() => Promise<string[]>> {
	await volet(page).evaluate((zone) => {
		const vus = new Set<string>();
		Object.assign(window, { vus });
		new MutationObserver(() => zone.querySelectorAll('button').forEach((un) => vus.add(un.textContent ?? ''))).observe(zone, { subtree: true, childList: true, characterData: true });
	});
	return () => page.evaluate(() => [...(window as unknown as { vus: Set<string> }).vus]);
}
