// De la feuille « Exporter » au fichier fini, contre le vrai moteur : ce qu'on y choisit est ce que le fichier contient.
import { execFileSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import path from 'node:path';
import { avis, bouton, feuille } from './exportDonnees.ts';
import { PROGRAMME, brancher } from './iaBranchee.ts';
import { coderSansMateriel } from './montage/fil.ts';
import { ouvrirReel, plans } from './montageReel.ts';
import { expect, type Page } from './page.ts';
import { capture } from './regard.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const COMMANDE = process.platform === 'darwin' ? 'Meta' : 'Control';
const FIN_MS = 60_000;

const mesurer = (fichier: string) => {
	const { streams, format } = JSON.parse(execFileSync('ffprobe', ['-v', 'error', '-show_streams', '-show_format', '-of', 'json', fichier]).toString()) as { streams: Record<string, string | number>[]; format: { duration: string } };
	const de = (sorte: string) => streams.find(({ codec_type }) => codec_type === sorte);
	const [image, son] = [de('video'), de('audio')];
	return { codec: image?.codec_name, cadre: `${image?.width}x${image?.height}`, cadence: image?.r_frame_rate, images: Number(image?.nb_frames), son: son?.codec_name, dureeS: Number(format.duration) };
};
/** Les vidéos finies, où que Régie les ait rangées. */
const finales = (reel: VraiBanc) => readdirSync(reel.racine, { recursive: true, encoding: 'utf8' }).filter((lieu) => lieu.endsWith('.mp4') && lieu.includes('-finale'));
const noms = (reel: VraiBanc) => finales(reel).map((lieu) => path.basename(lieu).normalize('NFC'));
const rondeaux = (page: Page) => page.getByRole('navigation', { name: 'Onglets', exact: true }).locator('.rondeau');

test('exporté depuis la feuille : taille, cadence, durée et son sont ceux qu’elle promettait', async ({ page, reel }) => {
	test.setTimeout(120_000);
	await coderSansMateriel(page);
	const { ecrit } = await ouvrirReel(page, reel);
	const dureeS = (await ecrit()).plans.reduce((somme, plan) => somme + plan.duree_s, 0);
	await page.keyboard.press(`${COMMANDE}+e`);
	const ici = feuille(page);
	// Un nom avec un point, un accent et un signe refusé : la feuille l'écrit comme le moteur le rangera.
	await ici.getByRole('textbox').fill('Été/potager.v2');
	await ici.getByRole('radio', { name: '720p' }).click();
	await ici.getByRole('radio', { name: '24' }).click();
	await expect(ici).toContainText('Été_potager.v2-finale.mp4');
	const cadre = /(\d+) × (\d+)/.exec(await ici.locator('figcaption').innerText())!.slice(1).join('x');
	await ici.getByRole('textbox').press('Enter');
	await expect(ici).toHaveCount(0);
	await expect(bouton(page)).toContainText('Arrêter');
	await expect(avis(page)).toContainText('Été_potager.v2-finale.mp4 est prêt', { timeout: FIN_MS });
	await capture(page, 'reel-editeur-exporter');
	expect(noms(reel)).toEqual(['Été_potager.v2-finale.mp4']);
	const fini = mesurer(reel.chemin(finales(reel)[0]!));
	console.log(`plans : ${dureeS} s ; fichier : ${JSON.stringify(fini)}`);
	expect(fini).toMatchObject({ codec: 'h264', cadre, cadence: '24/1', images: Math.round(dureeS * 24), son: 'aac' });
	expect(Math.abs(fini.dureeS - dureeS)).toBeLessThan(0.05);

	await avis(page).getByRole('button', { name: 'Montrer dans le dossier' }).click();
	await expect.poll(async () => JSON.stringify(await reel.gestes()).normalize('NFC')).toContain('potager.v2-finale.mp4');
	// La même vidéo une seconde fois : la feuille le dit, et la version d'avant est remplacée.
	await bouton(page).click();
	await expect(ici).toContainText('est déjà là');
	await ici.getByRole('button', { name: 'Exporter' }).click();
	await expect(avis(page)).toContainText('est prêt', { timeout: FIN_MS });
	expect(noms(reel)).toHaveLength(1);
	await avis(page).getByRole('button', { name: 'Voir la vidéo' }).click();
	await expect(page).toHaveURL(/#\/video\//);
	await expect(page.getByRole('main', { name: 'Semis au balcon' })).toBeVisible();
});

test('changer d’onglet, d’écran, recharger la page : l’export finit, et l’avis arrive une seule fois', async ({ page, reel }) => {
	test.setTimeout(120_000);
	await coderSansMateriel(page);
	const { video } = await ouvrirReel(page, reel);
	let lacher = () => {};
	let porte = new Promise<void>((suite) => { lacher = suite; });
	await page.route('**/export/**', async (route) => { await porte; await route.fallback().catch(() => undefined); });
	const vus: string[] = [];
	await page.exposeFunction('noterAvis', (texte: string) => { vus.push(texte); });
	await page.addInitScript(() => {
		new MutationObserver((changements) => { for (const { addedNodes } of changements) for (const un of addedNodes) if (un instanceof HTMLElement && un.matches('.avis')) (window as unknown as { noterAvis: (texte: string) => void }).noterAvis(un.innerText); }).observe(document, { childList: true, subtree: true });
	});
	await bouton(page).click();
	await feuille(page).getByRole('button', { name: 'Exporter' }).click();
	await expect(rondeaux(page)).toHaveCount(1);
	await page.getByRole('button', { name: 'Nouvel onglet' }).click();
	await expect(page.locator('main')).toBeVisible();
	await expect(rondeaux(page)).toHaveCount(1);
	await expect(bouton(page)).toHaveCount(0);
	const ancienne = lacher;
	porte = new Promise<void>((suite) => { lacher = suite; });
	await page.reload();
	ancienne();
	await expect(rondeaux(page)).toHaveCount(1);
	await page.getByRole('navigation', { name: 'Rubriques' }).getByRole('link', { name: 'Musiques' }).click();
	expect(vus).toEqual([]);
	lacher();
	await expect(avis(page)).toContainText('Semis au balcon-finale.mp4 est prêt', { timeout: FIN_MS });
	await expect(rondeaux(page)).toHaveCount(0);
	await page.goto(`${reel.adresse}/#/montage/${video}`);
	await page.reload();
	await expect(plans(page)).toHaveCount(3);
	await expect(bouton(page)).toHaveText('Exporter');
	await page.waitForTimeout(500);
	expect(vus).toHaveLength(1);
	expect(noms(reel)).toEqual(['Semis au balcon-finale.mp4']);
});

test('lancé par une vraie IA : même rond, même « Arrêter » sans panne, même avis', async ({ page, reel }) => {
	test.setTimeout(120_000);
	reel.options = ['--programme-ia', PROGRAMME];
	await coderSansMateriel(page);
	const { video } = await ouvrirReel(page, reel);
	// Celui de la création : le seul avis à craindre ensuite est celui de l'export.
	await avis(page).getByRole('button', { name: 'Fermer' }).click();
	let lacher = () => {};
	const porte = new Promise<void>((suite) => { lacher = suite; });
	await page.route('**/export/**', async (route) => { await porte; await route.fallback().catch(() => undefined); });
	const ia = await brancher(reel);
	try {
		const exporter = async () => {
			const [faite] = (await ia.outil('agir', { quoi: 'Essai', actions: [{ type: 'exporter_montage', video, nom: 'Vu par une IA', taille: '720p', images_par_s: 30, qualite: 'legere' }] })).actions;
			expect(faite.fait, faite.refus).toBe(true);
		};
		await exporter();
		await expect(rondeaux(page)).toHaveCount(1);
		await expect(bouton(page)).toContainText('Arrêter');
		await bouton(page).click();
		await expect(bouton(page)).toHaveText('Exporter');
		await expect(rondeaux(page)).toHaveCount(0);
		await expect(avis(page)).toHaveCount(0);
		lacher();
		await exporter();
		await expect(avis(page)).toContainText('Vu par une IA-finale.mp4 est prêt', { timeout: FIN_MS });
		expect(noms(reel)).toEqual(['Vu par une IA-finale.mp4']);
	} finally {
		ia.fermer();
	}
});
