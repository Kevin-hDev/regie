// Le tour de toutes les pages de l'exemple, volets d'une vidéo compris.
import { expect, type Page } from '@playwright/test';

const PAGES = ['accueil', 'videos/a-trier', 'videos/finir', 'videos/pretes', 'videos/toutes', 'videos/programmees', 'videos/publiees', 'calendrier', 'chiffres', 'retours', 'automations', 'idees', 'musiques', 'bruitages', 'images', 'outils', 'menage', 'erreurs', 'reglages', 'reglages/apparence', 'reglages/dossiers', 'reglages/comptes', 'reglages/videos', 'reglages/connexions', 'reglages/ia', 'reglages/version'];
const VOLETS = ['musique', 'couverture', 'retours', 'legende', 'sorties', 'controle', 'paroles', 'script', 'fichiers'];
export const VIDEOS = ['Tomates cerises en pot', 'Radis en 25 jours'];

/** Une page qui charge encore ne montre pas tous ses textes : on attend qu'elle ne tourne plus et ne change plus. */
async function posee(page: Page): Promise<void> {
	let avant = '';
	await expect.poll(async () => {
		const [vu, charge] = await page.evaluate(() => [document.body.innerText, document.querySelector('main .tourne') !== null] as const);
		const pareil = vu === avant && !charge;
		avant = vu;
		return pareil;
	}, { intervals: [150], timeout: 20_000 }).toBe(true);
}

export async function parcourir(page: Page, adresse: string, videos: string[], attendre: () => Promise<void>, voir: (nom: string) => Promise<void>): Promise<void> {
	const adresses = [...PAGES.map((nom) => [nom, nom]), ...videos.flatMap((id, rang) => VOLETS.map((volet) => [`video-${rang}-${volet}`, `video/${id}?onglet=${volet}`]))] as [string, string][];
	// Les mesures finies : leur ligne « travaux en cours » n'est pas la même à chaque passage.
	// L'onglet gardé d'un tour d'avant peut montrer une vidéo de l'exemple d'avant.
	await page.goto(`${adresse}/#/accueil`);
	await expect(page.locator('main')).toBeVisible();
	await attendre();
	for (const [nom, ou] of adresses) {
		await page.goto(`${adresse}/#/${ou}`);
		await expect(page.locator('main')).toBeVisible();
		await page.waitForLoadState('networkidle');
		await posee(page);
		await voir(nom);
	}
}
