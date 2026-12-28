// Les gestes du contrôle avant publication sur les vraies commandes, faits à l'écran comme une personne.
import { expect, type Page } from '@playwright/test';
import { PLANCHE_IMAGES } from '../ecrans/plateforme/contrat/bornes.ts';
import { pointDe } from './controleDonnees.ts';
import { bouton } from './videoDonnees.ts';
import type { VraiBanc } from './vraiBanc.ts';

/** Mesurer une vraie vidéo prend le temps qu'il faut, surtout quand plusieurs essais tournent à la fois. */
const MESURE = { timeout: 30_000 };
export const PRETE = 'Prête';

const dite = (page: Page) => page.locator('.reponse-controle [role="status"]');
const enTete = (page: Page) => page.locator('.vers-controle');
const ouverts = (page: Page) => page.locator('.points > li:is([data-etat="a_regler"], [data-etat="pas_verifie"])');

/** La même réponse sous le titre et en haut du volet. */
export async function repond(page: Page, texte: string): Promise<void> {
	await expect(dite(page)).toHaveText(texte, MESURE);
	await expect(enTete(page)).toHaveText(texte);
}

/** Il manque ces points, eux seuls, et l'écran les compte. Sous le titre, ce que l'étape demande passe devant. */
export async function ilManque(page: Page, ...points: [string, string][]): Promise<void> {
	await expect(dite(page)).toHaveText(`Il manque ${points.length} chose${points.length > 1 ? 's' : ''}`, MESURE);
	await expect(page.getByRole('main')).not.toContainText(PRETE);
	await expect(ouverts(page).locator('.nom-point')).toHaveText(points.map(([nom]) => nom));
	for (const [nom, phrase] of points) await expect(pointDe(page, nom)).toContainText(phrase);
}

export async function creerCompte(page: Page, reel: VraiBanc, nom = 'Cuisine du soir'): Promise<void> {
	await page.goto(`${reel.adresse}/#/reglages/comptes`);
	await bouton(page, 'Ajouter un compte').click();
	const feuille = page.getByRole('dialog', { name: 'Ajouter un compte' });
	await feuille.getByRole('textbox', { name: 'Nom du compte' }).fill(nom);
	for (const reseau of ['TikTok', 'Instagram']) await feuille.getByRole('switch', { name: reseau, exact: true }).click();
	await feuille.getByRole('button', { name: 'Ajouter', exact: true }).click();
	await expect(page.getByRole('region', { name: 'Comptes' }).getByRole('group', { name: nom, exact: true })).toBeVisible();
}

export async function mettreEnCours(page: Page): Promise<void> {
	await page.getByRole('button', { name: /^Étape/ }).click();
	await page.getByRole('menuitemradio', { name: 'Finition' }).click();
	await expect(page.locator('.avis')).toContainText('« Finition »');
}

/** Regarde la planche : ses images sont là avant de répondre. */
export async function regarder(page: Page, verdict = "Rien n'est caché"): Promise<void> {
	await bouton(page, 'Regarder').click();
	await expect.poll(() => page.locator('.vignette img').evaluateAll((images) => images.map((image) => (image as HTMLImageElement).naturalWidth > 0)), MESURE).toEqual(Array(PLANCHE_IMAGES).fill(true));
	await bouton(page, verdict).click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
}

/** Revenir à la fenêtre de Régie, après avoir changé un fichier dans une autre appli. */
export const revenir = (page: Page) => page.evaluate(() => { dispatchEvent(new Event('focus')); });

/** Fermer Régie, puis la rouvrir sur le contrôle de cette vidéo. La page d'abord : sinon elle verrait son banc s'arrêter. */
export async function rouvrir(page: Page, reel: VraiBanc, video: string): Promise<void> {
	await page.goto('about:blank');
	await reel.lancer('Films');
	await controler(page, reel, video);
}

/** Tout ce que la réponse a dit depuis, même un instant. */
export async function noterReponses(page: Page): Promise<() => Promise<string[]>> {
	await page.evaluate(() => {
		const dites: string[] = [];
		Object.assign(window, { dites });
		const noter = () => dites.push(...[...document.querySelectorAll('.vers-controle, .reponse-controle [role="status"], .reseaux-vises .etat')].map((dite) => dite.textContent ?? ''));
		new MutationObserver(noter).observe(document.body, { subtree: true, childList: true, characterData: true });
	});
	return () => page.evaluate(() => [...new Set((window as unknown as { dites: string[] }).dites)]);
}

/** Exportée à nouveau sous le même nom, pendant que Régie est ouverte. */
export async function exporter(page: Page, reel: VraiBanc, relatif: string, recette: string): Promise<void> {
	reel.film(relatif, recette);
	await revenir(page);
}

export const ouvrir = (page: Page, reel: VraiBanc, video: string, onglet: string) => page.goto(`${reel.adresse}/#/video/${video}?onglet=${onglet}`);
export const controler = (page: Page, reel: VraiBanc, video: string) => ouvrir(page, reel, video, 'controle');

/** Met la vidéo en cours et règle tout ce que son dossier ne donne pas : la musique, et les boutons des réseaux. Rend son identifiant. */
export async function regler(page: Page, reel: VraiBanc, titre = 'Pain'): Promise<string> {
	const video = await reel.id(titre);
	await ouvrir(page, reel, video, 'musique');
	await mettreEnCours(page);
	await bouton(page, 'Pas de musique').click();
	await controler(page, reel, video);
	await expect(pointDe(page, 'Musique')).toHaveAttribute('data-etat', 'bon');
	await regarder(page);
	return video;
}

/** Le dossier d'une vidéo : son film, sa couverture et sa légende. */
export function dossier(reel: VraiBanc, titre = 'Pain', recette = 'saine.mp4'): void {
	reel.film(`Films/${titre}/montage.mp4`, recette);
	reel.film(`Films/${titre}/couverture.jpg`, 'affiche.jpg');
	reel.texte(`Films/${titre}/legende.txt`, `Le ${titre.toLowerCase()} de ce soir.`);
}
