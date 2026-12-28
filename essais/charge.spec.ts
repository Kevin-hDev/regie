// 2 000 vidéos sur les vraies commandes : ce que la personne attend, mesuré dans la page. À part : npm run ecran:charge.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { expect, type Locator, type Page } from '@playwright/test';
import type { Etape } from '../ecrans/plateforme/contrat/Etape.ts';
import { media } from './medias.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

test.use({ profil: 'release' });
const VIDEOS = 2000;
const OUVERTURE_MS = 3000;
const CLIC_MS = 200;
const ETAPES = ['idee', 'script', 'tournage-montage', 'finition', 'prete'];
const titre = (rang: number) => `Vidéo ${String(rang).padStart(4, '0')}`;

/** FFmpeg lancé 2 000 fois prendrait des minutes : une boîte « free » à la fin d'un MP4 suffit à le rendre unique. */
function remplir(reel: VraiBanc): void {
	const film = readFileSync(media('court.mp4'));
	for (let rang = 0; rang < VIDEOS; rang += 1) {
		const dossier = `Films/${titre(rang)}`;
		mkdirSync(reel.chemin(dossier), { recursive: true });
		const marque = Buffer.alloc(16, 'free');
		marque.writeUInt32BE(16, 0);
		marque.writeUInt32BE(rang, 8);
		writeFileSync(path.join(reel.chemin(dossier), 'montage.mp4'), Buffer.concat([film, marque]));
		reel.vieillir(`${dossier}/montage.mp4`);
		reel.texte(`${dossier}/script.txt`, `Le texte numéro ${rang}. ${rang % 100 === 0 ? 'Un bon levain.' : ''}`);
	}
}

/** Du clic à l'image où `attendu` (une expression JavaScript) devient vrai. */
async function duree(page: Page, geste: () => Promise<unknown>, attendu: string): Promise<number> {
	await page.evaluate((expression) => {
		const vrai = new Function(`return ${expression}`) as () => boolean;
		const mesure = window as unknown as { duree: number | null };
		mesure.duree = null;
		addEventListener('click', ({ timeStamp }) => {
			const voir = () => requestAnimationFrame(() => { if (vrai()) requestAnimationFrame((fin) => { mesure.duree = fin - timeStamp; }); else voir(); });
			voir();
		}, { capture: true, once: true });
	}, attendu);
	await geste();
	await expect.poll(() => page.evaluate(() => (window as unknown as { duree: number | null }).duree), { timeout: 20_000, intervals: [20] }).not.toBeNull();
	return page.evaluate(() => (window as unknown as { duree: number }).duree);
}

/** Un défilement d'un bout à l'autre en trois secondes : le plus long moment où un endroit de la liste reste sans vidéo ou sans son affiche. */
const plusLongTrou = (liste: Locator) => liste.evaluate(async (zone) => {
	const cadre = zone.getBoundingClientRect();
	const plein = () => [0.2, 0.5, 0.8].every((part) => {
		const video = document.elementsFromPoint(cadre.left + cadre.width / 4, cadre.top + cadre.height * part).find((un) => un.closest('[role=option]'))?.closest('[role=option]');
		return video && [...video.querySelectorAll('img')].every(({ complete }) => complete);
	});
	let [bon, trou] = [performance.now(), 0];
	for (let image = 0; image <= 180; image += 1) {
		zone.scrollTop = (zone.scrollHeight * image) / 180;
		await new Promise(requestAnimationFrame);
		if (plein()) bon = performance.now();
		else trou = Math.max(trou, performance.now() - bon);
	}
	return Math.round(trou);
});

test('2 000 vidéos : ouvrir, choisir, classer, filtrer, changer d’affichage, défiler @charge', async ({ page, reel }) => {
	test.setTimeout(900_000);
	page.setDefaultTimeout(20_000);
	const mesures: Record<string, number> = {};
	const noter = async (nom: string, geste: () => Promise<unknown>, attendu: string) => { mesures[nom] = Math.round(await duree(page, geste, attendu)); };
	remplir(reel);
	let depuis = performance.now();
	await reel.preparer('Films', 'dossier');
	mesures['ajouter le dossier (hors écran)'] = Math.round(performance.now() - depuis);
	const vues = await reel.agir<'videos'>({ type: 'videos' });
	expect(vues).toHaveLength(VIDEOS);
	const lots: Etape[] = [...ETAPES.map((etape): Etape => ({ type: 'en_cours', liste: 'video-courte', etape })), { type: 'publiee' }];
	for (const [rang, etape] of lots.entries()) await reel.agir<'classer'>({ type: 'classer', videos: vues.filter((_, un) => un % lots.length === rang).map(({ id }) => id), etape });

	const ouvrir = async (nom: string) => {
		await page.goto('about:blank');
		depuis = performance.now();
		await page.goto(`${reel.adresse}/#/videos/toutes`);
		await page.locator('.ligne-video').first().click();
		await expect(page.locator('.apercu')).toBeVisible();
		mesures[nom] = Math.round(performance.now() - depuis);
	};
	await ouvrir('ouvrir la liste, vignettes en préparation');
	await expect.poll(async () => (await reel.agir<'travaux'>({ type: 'travaux' })).some(({ etat }) => etat.type === 'en_cours' || etat.type === 'en_attente'), { timeout: 600_000, intervals: [2000] }).toBe(false);
	await ouvrir('ouvrir la liste');

	await noter('choisir une vidéo', () => page.locator('.ligne-video').nth(3).click(), "document.querySelectorAll('[role=option]')[3].getAttribute('aria-current') === 'true'");
	for (const etape of ['Script', 'Abandonnée', 'Finition']) {
		await page.locator('.apercu .bouton-menu').click();
		await noter(`changer d'étape (${etape})`, () => page.getByRole('menuitemradio', { name: etape }).click(), `document.querySelector('.apercu .bouton-menu').textContent === '${etape}'`);
	}
	// Son volet, quel qu'il soit : celui qui s'ouvre dépend de l'étape, et la sixième n'a pas toujours la même.
	await noter('ouvrir une vidéo', () => page.locator('.ligne-video').nth(5).dblclick(), "document.querySelector('[role=tabpanel].volet')?.childElementCount > 0");
	await noter('revenir à la liste', () => page.getByRole('button', { name: 'Précédent', exact: true }).click(), "document.querySelectorAll('.ligne-video').length > 10");
	const compte = "Number(document.querySelector('.outils p').textContent.replace(/\\D/g, ''))";
	await page.getByRole('button', { name: 'Filtres' }).click();
	await noter('filtrer', () => page.getByRole('menuitemcheckbox', { name: 'En ligne' }).click(), `${compte} < 500`);
	await noter('retirer le filtre', () => page.getByRole('menuitemcheckbox', { name: 'En ligne' }).click(), `${compte} > 1000`);
	await page.keyboard.press('Escape');
	await noter('passer en grille', () => page.getByRole('radio', { name: "Grille d'affiches" }).click(), "document.querySelector('.carte-video') !== null");
	mesures['plus long trou, grille'] = await plusLongTrou(page.getByRole('listbox'));
	await noter('passer en colonnes', () => page.getByRole('radio', { name: 'Colonnes par étape' }).click(), "document.querySelectorAll('.carte-colonne').length > 20");
	await noter('revenir en liste', () => page.getByRole('radio', { name: 'Liste' }).click(), "document.querySelector('.ligne-video') !== null");
	mesures['plus long trou, liste'] = await plusLongTrou(page.getByRole('listbox'));
	console.table(mesures);
	for (const [nom, valeur] of Object.entries(mesures)) expect.soft(valeur, nom).toBeLessThan(nom.startsWith('ouvrir la') ? OUVERTURE_MS : nom.startsWith('ajouter') ? Infinity : CLIC_MS);
});
