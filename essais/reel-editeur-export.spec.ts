// L'export d'un montage, du vrai moteur au fichier fini : la page dessine et code, Régie reçoit, assemble et range.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, renameSync } from 'node:fs';
import path from 'node:path';
import type { Page } from '@playwright/test';
import type { CadragePlan } from '../ecrans/plateforme/contrat/CadragePlan.ts';
import type { ExportEnCours } from '../ecrans/plateforme/contrat/ExportEnCours.ts';
import type { Plan } from '../ecrans/plateforme/contrat/Plan.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { coderSansMateriel, suivreLesFils, vus } from './montage/fil.ts';
import { plan } from './montage/film.ts';
import { expect } from './page.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

type Module<T extends string> = T extends 'couches' ? typeof import('../ecrans/montage/couches.ts') : T extends 'peintre' ? typeof import('../ecrans/montage/peintre.ts') : typeof import('../ecrans/montage/lireMedia.ts');

const ffmpeg = (...args: string[]) => execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-y', ...args]);
// Passée par le rouge, le vert et le bleu, puis adoucie : la mire brute porte des couleurs qu'aucun écran ne montre.
const mire = (taille: string, duree: number) => ['-f', 'lavfi', '-i', `testsrc2=s=${taille}:r=30:d=${duree}`, '-vf', 'format=gbrp,gblur=4,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709'];
const H264 = ['-c:v', 'libx264', '-preset', 'ultrafast', '-crf', '14', '-g', '30'];
const droit: CadragePlan = { mode: 'tout_montrer', zoom: 1, rotation: 0, x: 0, y: 0, miroir: false, opacite: 1, coupe: { haut: 0, bas: 0, gauche: 0, droite: 0 } };

/** Le montage de `semis.mp4` ; `refaire` rend ses plans, d'après l'identifiant de chaque fichier. */
async function monter(reel: VraiBanc, depart: string[], autres: string[] = [], refaire?: (de: Record<string, string>) => Plan[]): Promise<string> {
	mkdirSync(reel.chemin('videos/film'), { recursive: true });
	ffmpeg(...depart, reel.chemin('videos/film/semis.mp4'));
	reel.vieillir('videos/film/semis.mp4');
	await reel.preparer('videos', 'dossier');
	const [{ id: video }] = await reel.agir<'videos'>({ type: 'videos' });
	await reel.agir<'monter'>({ type: 'monter', video });
	if (!refaire) return video;
	for (const autre of autres) { renameSync(reel.chemin(autre), reel.chemin(`videos/film/${autre}`)); reel.vieillir(`videos/film/${autre}`); }
	const { source } = (await reel.agir<'video'>({ type: 'video', video })).fiche;
	await finir(reel, await reel.agir<'ajouter_au_montage'>({ type: 'ajouter_au_montage', video, ajouts: autres.map((nom) => ({ type: 'fichier', source, chemin: `film/${nom}` })), copier: false, a_s: null, remplace: null }));
	const lu = await reel.agir<'lire_montage'>({ type: 'lire_montage', video });
	if (lu.type !== 'ouvert') throw new Error(`Montage ${lu.type}`);
	const { plans, medias, revision } = lu.vu.montage;
	await reel.agir<'changer_montage'>({ type: 'changer_montage', video, revision, geste: 'ajouter', aimant: true, changements: [
		...plans.map(({ id }) => ({ quoi: 'retirer_plan' as const, id })),
		...refaire(Object.fromEntries(medias.map(({ id, nom }) => [nom, id]))).map((un, rang) => ({ quoi: 'poser_plan' as const, plan: un, rang })),
	] });
	return video;
}
async function etatDe(reel: VraiBanc, { id }: Travail) {
	return (await reel.agir<'travaux'>({ type: 'travaux' })).find((un) => un.id === id)?.etat;
}
async function finir(reel: VraiBanc, travail: Travail, timeout = 60_000): Promise<void> {
	const enRoute = async () => ['en_attente', 'en_cours'].includes((await etatDe(reel, travail))?.type ?? '');
	await expect.poll(enRoute, { timeout }).toBe(false);
	expect(await etatDe(reel, travail) ?? { type: 'fini' }).toMatchObject({ type: 'fini' });
}
const exporter = (reel: VraiBanc, video: string, suite: Partial<{ taille: '720p' | '1080p'; images_par_s: number }> = {}) =>
	reel.agir<'exporter_montage'>({ type: 'exporter_montage', video, nom: 'semis', taille: '720p', images_par_s: 30, qualite: 'conseillee', ...suite });
/** Ce que le moteur a donné à dessiner, tel que la page l'a reçu. */
const aDessiner = async (page: Page) => (await (await page.waitForResponse((r) => r.url().endsWith('/agir') && r.request().postDataJSON().type === 'commencer_export' && r.ok())).json()).donnees as ExportEnCours;
/** L'écart, en décibels, entre l'aperçu peint à neuf et la même image de la vidéo finie. */
async function ecarts(page: Page, reel: VraiBanc, voulu: ExportEnCours, finale: string, images: number[]): Promise<number[]> {
	const lues = reel.chemin('images.rgba');
	ffmpeg('-i', finale, '-vf', `select='${images.map((n) => `eq(n,${n})`).join('+')}',scale=in_color_matrix=bt709:in_range=tv:out_range=pc:flags=accurate_rnd+full_chroma_int+full_chroma_inp,format=rgba`, '-fps_mode', 'passthrough', '-f', 'rawvideo', lues);
	await page.route('**/essai/m/*', async (route) => route.fulfill({ response: await route.fetch({ url: `${reel.adresse}/${new URL(route.request().url()).pathname.replace('/essai/', '')}` }) }));
	const poids = voulu.largeur * voulu.hauteur * 4;
	const finies = readFileSync(lues);
	expect(finies.length).toBe(poids * images.length);
	// Une à la fois : quatre-vingts mégaoctets d'un coup font tomber la page.
	await page.route('**/essai/image/*', (route) => { const rang = Number(path.basename(route.request().url())); return route.fulfill({ body: finies.subarray(rang * poids, (rang + 1) * poids) }); });
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await page.goto('/vide.html');
	return page.evaluate(async ({ voulu, images, poids }) => {
		const charger = <T extends 'couches' | 'peintre' | 'lireMedia'>(nom: T): Promise<Module<T>> => import(`/montage/${nom}.ts`);
		const [{ couches }, { peintre }, { ouvrirVideo, ouvrirPhoto }] = [await charger('couches'), await charger('peintre'), await charger('lireMedia')];
		const cadre = { l: voulu.largeur, h: voulu.hauteur };
		const main = peintre(new OffscreenCanvas(cadre.l, cadre.h));
		const [apercu, rendus] = [new Uint8Array(poids), [] as number[]];
		for (const [rang, n] of images.entries()) {
			const [couche] = couches(voulu.montage, (n + 0.01) / voulu.images_par_s, cadre);
			if (couche.sorte !== 'image') throw new Error('Un plan est une image');
			const [adresse, photo] = [`/essai/${voulu.medias[couche.media]}`, voulu.montage.medias.find(({ id }) => id === couche.media)!.genre === 'image'];
			const media = photo ? null : await ouvrirVideo(adresse);
			const image = media ? (await media.imageA(couche.instantS))! : await ouvrirPhoto(adresse);
			main.peindre(voulu.montage.format.fond, [{ couche, image }]);
			main.lire('rgba', apercu);
			image.close();
			media?.fermer();
			const finie = new Uint8Array(await (await fetch(`/essai/image/${rang}`)).arrayBuffer());
			let somme = 0;
			for (let i = 0; i < poids; i++) if (i % 4 !== 3) somme += (apercu[i] - finie[i]) ** 2;
			rendus.push(10 * Math.log10(255 ** 2 / (somme / (poids * 0.75))));
		}
		main.fermer();
		return rendus;
	}, { voulu, images, poids });
}

for (const { nom, secours, demande, images } of [
	{ nom: 'par la voie normale', secours: false, demande: { taille: '1080p', images_par_s: 30 }, images: [0, 13, 27, 44, 45, 60, 89, 90, 100, 119] },
	// Une autre cadence que celle du montage : l'image n se dessine à n / 24.
	{ nom: 'par le secours', secours: true, demande: { taille: '720p', images_par_s: 24 }, images: [0, 11, 22, 35, 36, 50, 71, 72, 80, 95] },
] as const) test(`trois plans, un tourné, un recadré, une photo : dix images égales à l’aperçu, ${nom}`, async ({ page, reel }) => {
	test.setTimeout(120_000);
	ffmpeg(...mire('1280x720', 3), ...H264, reel.chemin('droite.mp4'));
	ffmpeg('-display_rotation:v:0', '90', '-i', reel.chemin('droite.mp4'), '-c', 'copy', reel.chemin('tournee.mp4'));
	ffmpeg('-i', reel.chemin('droite.mp4'), '-frames:v', '1', reel.chemin('recolte.png'));
	const video = await monter(reel, [...mire('1080x1920', 4), ...H264], ['tournee.mp4', 'recolte.png'], (de) => [
		plan('a', de['tournee.mp4']!, 1, 1.5, { cadrage: { ...droit, rotation: 30 } }),
		plan('b', de['semis.mp4']!, 0.5, 1.5, { cadrage: { ...droit, mode: 'remplir', zoom: 1.4, x: 0.1, y: -0.05, coupe: { haut: 0.1, bas: 0, gauche: 0, droite: 0.2 } } }),
		plan('c', de['recolte.png']!, 0, 1, { cadrage: { ...droit, miroir: true } }),
	]);

	await suivreLesFils(page);
	if (!secours) await coderSansMateriel(page);
	await page.goto(`${reel.adresse}/#/videos`);
	const recu = aDessiner(page);
	const travail = await exporter(reel, video, demande);
	const voulu = await recu;
	await finir(reel, travail);
	expect(await vus(page)).toEqual(secours ? [false, true] : [false]);
	const rendus = await ecarts(page, reel, voulu, reel.chemin('videos/film/semis-finale.mp4'), [...images]);
	console.log(`${nom} : ${rendus.map((db) => db.toFixed(1)).join(', ')} dB`);
	expect(Math.min(...rendus)).toBeGreaterThanOrEqual(35);
});

test('deux minutes de noir : rien à envoyer, mais la page donne signe de vie, et l’export aboutit', async ({ page, reel }) => {
	test.setTimeout(180_000);
	const video = await monter(reel, ['-f', 'lavfi', '-i', 'color=black:s=360x640:r=30:d=120', ...H264, '-pix_fmt', 'yuv420p']);
	await suivreLesFils(page);
	await coderSansMateriel(page);
	const recus: number[] = [];
	page.on('request', (demande) => { const [, image] = /\/export\/.*&i=(\d+)$/.exec(demande.url()) ?? []; if (image) recus.push(Number(image)); });
	await page.goto(`${reel.adresse}/#/videos`);
	await finir(reel, await exporter(reel, video), 150_000);
	expect(await vus(page)).toEqual([false]);
	// Le moteur abandonne après une minute de silence. Un ordinateur lent dessine soixante images bien avant.
	expect(Math.max(...recus.map((image, rang) => image - (recus[rang - 1] ?? 0)))).toBeLessThanOrEqual(60);
	expect(recus.at(-1)).toBe(3600);
});

test('changer d’écran et d’onglet pendant un export ne l’arrête pas ; recharger la page le fait reprendre', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const video = await monter(reel, [...mire('360x640', 5), ...H264]);
	await suivreLesFils(page);
	await coderSansMateriel(page);
	let lacher = () => {};
	let porte = new Promise<void>((suite) => { lacher = suite; });
	await page.route('**/export/**', async (route) => { await porte; await route.fallback().catch(() => undefined); });
	await page.goto(`${reel.adresse}/#/montage/${video}`);
	const travail = await exporter(reel, video);
	await expect.poll(() => page.workers().length).toBe(1);
	const [fil] = page.workers();
	for (const ecran of ['videos', 'reglages', `montage/${video}`, 'videos/montages']) { await page.goto(`${reel.adresse}/#/${ecran}`); await expect(page.locator('main')).toBeVisible(); }
	expect(page.workers()).toEqual([fil]);
	expect((await etatDe(reel, travail))?.type).toBe('en_cours');
	const ancienne = lacher;
	porte = new Promise<void>((suite) => { lacher = suite; });
	await page.reload();
	ancienne();
	await expect.poll(() => vus(page)).toEqual([false]);
	expect((await etatDe(reel, travail))?.type).toBe('en_cours');
	lacher();
	await finir(reel, travail);
	const [, images] = execFileSync('ffprobe', ['-v', 'error', '-count_packets', '-select_streams', 'v', '-show_entries', 'stream=nb_read_packets', '-of', 'csv', reel.chemin('videos/film/semis-finale.mp4')]).toString().trim().split(',');
	expect(Number(images)).toBe(150);
	expect(page.workers()).toEqual([]);
});

test('le secours raté lui aussi : l’export s’arrête, et Régie dit quoi faire', async ({ page, reel }) => {
	const video = await monter(reel, [...mire('360x640', 1), ...H264]);
	await suivreLesFils(page);
	await page.route('**/export/**', (route) => route.fulfill({ status: 500 }));
	await page.goto(`${reel.adresse}/#/videos`);
	const travail = await exporter(reel, video);
	await expect.poll(() => etatDe(reel, travail), { timeout: 20_000 }).toEqual({ type: 'echec', message: "La vidéo n'a pas pu être dessinée jusqu'au bout. Recommence, ou choisis une taille plus petite." });
	expect(await vus(page)).toEqual([false, true]);
	expect(page.workers()).toEqual([]);
});

test('dix minutes : l’éclair et le bip de chaque minute restent ensemble jusqu’à la dernière @charge', async ({ page, reel }) => {
	test.setTimeout(900_000);
	const chaque = 'gte(mod(t,60),59)*lt(mod(t,60),59.2)';
	const video = await monter(reel, ['-f', 'lavfi', '-i', 'color=white:s=360x640:r=30:d=600', '-f', 'lavfi', '-i', `aevalsrc='0.5*sin(2*PI*1000*t)*${chaque}':s=48000:d=600`, '-vf', `drawbox=color=black:t=fill:enable='not(${chaque})'`, ...H264, '-pix_fmt', 'yuv420p', '-c:a', 'aac']);
	await suivreLesFils(page);
	await coderSansMateriel(page);
	await page.goto(`${reel.adresse}/#/videos`);
	await finir(reel, await exporter(reel, video), 800_000);
	const finale = reel.chemin('videos/film/semis-finale.mp4');
	const lire = (...args: string[]) => execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-i', finale, ...args, '-'], { maxBuffer: 2 ** 28 });
	// Un octet par image, calée sur trente par seconde depuis zéro, et le son calé lui aussi : ce qu'un lecteur montre et joue.
	const images = lire('-map', 'v', '-vf', 'fps=30:start_time=0,scale=1:1:flags=area,format=gray', '-fps_mode', 'passthrough', '-f', 'rawvideo');
	const son = lire('-map', 'a', '-af', 'aresample=async=1:first_pts=0', '-ac', '1', '-ar', '48000', '-c:a', 'pcm_s16le', '-f', 's16le');
	expect(images.length).toBe(18_000);
	const eclairs = [...images.keys()].filter((n) => images[n]! > 128 && !(images[n - 1]! > 128)).map((n) => n / 30);
	const bips: number[] = [];
	for (let n = 0; n < son.length / 2; n++) if (Math.abs(son.readInt16LE(n * 2)) > 3000 && n / 48_000 > (bips.at(-1) ?? -1) + 1) bips.push(n / 48_000);
	console.log(`décalages : ${bips.map((bip, rang) => `${((bip - eclairs[rang]!) * 1000).toFixed(1)}`).join(', ')} ms`);
	expect(eclairs).toEqual(Array.from({ length: 10 }, (_, minute) => minute * 60 + 59));
	expect(bips).toHaveLength(10);
	for (const [rang, bip] of bips.entries()) expect(Math.abs(bip - eclairs[rang]!)).toBeLessThan(1 / 30);
});
