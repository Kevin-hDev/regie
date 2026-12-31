// Le fil d'export et la page qui le mène, devant un moteur joué : ce qu'ils font de chaque réponse, et ce qu'il en reste.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { EtatTravail } from '../ecrans/plateforme/contrat/EtatTravail.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { coderSansMateriel, suivreLesFils, vus } from './montage/fil.ts';
import { FILM } from './montage/film.ts';
import { compter, servir } from './montageFichiers.ts';
import { expect, test } from './page.ts';
import { banc } from './videoDonnees.ts';

const IMAGES = 165;
const A_DESSINER = { montage: FILM.montage, medias: { longue: 'essai/longue.mp4', autre: 'essai/autre.mp4' }, largeur: 360, hauteur: 640, images_par_s: 30, images: IMAGES, debit: 4_000_000, codec: 'avc1.640028' };
const travail = (etat: EtatTravail): Travail => ({ id: 't1', genre: 'export', video: 'v1', etat });
const RIEN = { textures: 0, images: 0, decodeurs: 0, encodeurs: 0 };

type Envoi = { image: number; octets: number };
type Options = { /** Le statut rendu à chaque envoi. */ repondre?: (envoi: Envoi) => number | Promise<number>; medias?: Record<string, string>; materiel?: boolean; lacheA?: number; /** Tant qu'elle attend, la première demande reste sans réponse ; puis le moteur dit « pas encore ». */ pasPret?: Promise<void> };

/** `lacheA` : l'image où l'encodeur lâche. `materiel` : comme l'appli, qui n'en trouve pas ici. */
async function mener(page: Page, { repondre = () => 204, medias = A_DESSINER.medias, materiel = false, lacheA, pasPret }: Options = {}) {
	const { demandes, annoncer } = await banc(page, { travaux: [travail({ type: 'en_cours', part: 0.1 })], commencer_export: { ...A_DESSINER, medias }, finir_export: { action: null } });
	let refusees = 0;
	await page.route('**/agir', async (route) => {
		if ((route.request().postDataJSON() as Action).type !== 'commencer_export' || !pasPret || refusees > 0) return route.fallback();
		refusees += 1;
		await pasPret;
		return route.fulfill({ status: 400, json: { code: 'occupe', message: 'Pas encore', reessayable: false } });
	});
	const envois: Envoi[] = [];
	await page.route('**/export/t1?*', async (route) => {
		const envoi = { image: Number(new URL(route.request().url()).searchParams.get('i')), octets: route.request().postDataBuffer()?.length ?? 0 };
		envois.push(envoi);
		await route.fulfill({ status: await repondre(envoi) }).catch(() => undefined);
	});
	await servir(page);
	await suivreLesFils(page);
	if (!materiel) await coderSansMateriel(page);
	const restes: unknown[] = [];
	await page.exposeFunction('noter', (reste: unknown) => { restes.push(reste); });
	await page.addInitScript(() => {
		new BroadcastChannel('reste').onmessage = ({ data }) => (window as unknown as { noter: (reste: unknown) => void }).noter(data);
		// La page coupe un fil dès son dernier mot : le compte doit pouvoir partir avant.
		const { terminate } = Worker.prototype;
		Worker.prototype.terminate = function () { setTimeout(() => terminate.call(this), 1500); };
	});
	await page.route('**/export/travail.ts*', async (route) => {
		const reponse = await route.fetch();
		const autour = (lacheA: number | null) => {
			const encodeurs: VideoEncoder[] = [];
			const { encode } = VideoEncoder.prototype;
			let codees = 0;
			VideoEncoder.prototype.encode = function (...args) { if (codees++ === lacheA) throw new Error('lâché'); encode.apply(this, args); };
			globalThis.VideoEncoder = new Proxy(VideoEncoder, { construct: (sorte, args) => { const un = Reflect.construct(sorte, args) as VideoEncoder; encodeurs.push(un); return un; } });
			const fermer = self.close.bind(self);
			const reste = () => ({ ...(self as unknown as { reste: () => Record<string, number> }).reste(), encodeurs: encodeurs.filter(({ state }) => state !== 'closed').length });
			// Un décodeur coupé en plein travail se ferme un instant après : ce qui reste au bout d'une seconde est un oubli.
			self.close = async () => {
				for (let tour = 0; tour < 20 && Object.values(reste()).some((n) => n > 0); tour++) await new Promise((suite) => { setTimeout(suite, 50); });
				new BroadcastChannel('reste').postMessage(reste());
				setTimeout(fermer, 100);
			};
		};
		await route.fulfill({ response: reponse, body: `${await reponse.text()}\n(${compter})();\n(${autour})(${lacheA ?? null});` });
	});
	await page.goto('/#/videos');
	const de = <T extends Action['type']>(type: T) => demandes.filter((une) => une.type === type) as Extract<Action, { type: T }>[];
	return { annoncer, envois, restes, refusees: () => refusees, finies: () => de('finir_export'), demandees: () => de('commencer_export') };
}

test('annoncé deux fois pendant que le moteur dit « pas encore » : un seul fil, chaque image, et rien ne reste', async ({ page }) => {
	let lacher = () => {};
	const mene = await mener(page, { pasPret: new Promise<void>((suite) => { lacher = suite; }) });
	await expect.poll(mene.refusees).toBe(1);
	await Promise.all([1, 2].map(() => mene.annoncer({ type: 'export', travail: 't1' })));
	lacher();
	await expect.poll(mene.finies).toEqual([{ type: 'finir_export', travail: 't1', images: IMAGES, panne: null }]);
	expect(await vus(page)).toEqual([false]);
	expect(mene.demandees()).toEqual([{ type: 'commencer_export', travail: 't1', secours: false }]);
	expect(mene.envois.filter(({ octets }) => octets === 0).map(({ image }) => image)).toEqual([60, 120]);
	await expect.poll(() => mene.restes).toEqual([RIEN]);
	await expect.poll(() => page.workers()).toEqual([]);
});

for (const statut of [404, 413, 500]) test(`un envoi refusé (${statut}) arrête tout, sans passer au secours`, async ({ page }) => {
	const mene = await mener(page, { repondre: () => statut });
	await expect.poll(mene.finies).toMatchObject([{ images: 0, panne: expect.stringContaining(`Le moteur a refusé l'image 60 (${statut})`) }]);
	expect(await vus(page)).toEqual([false]);
	expect(mene.envois).toHaveLength(1);
	await expect.poll(() => mene.restes).toEqual([RIEN]);
});

test('la page se recharge pendant l’export : ses envois coupés ne sont pas une panne, la suivante reprend tout', async ({ page }) => {
	let refuses = 1;
	await page.addInitScript(() => {
		const dire = Worker.prototype.postMessage;
		Worker.prototype.postMessage = function (this: Worker, message: unknown) {
			this.addEventListener('message', ({ data }) => {
				if (data.quoi === 'panne') setTimeout(() => location.reload(), 100);
			});
			dire.call(this, message as never);
		} as typeof dire;
	});
	const mene = await mener(page, { repondre: () => (refuses-- > 0 ? 404 : 204) });
	await expect.poll(mene.finies, { timeout: 15_000 }).toEqual([{ type: 'finir_export', travail: 't1', images: IMAGES, panne: null }]);
	expect(mene.demandees()).toHaveLength(2);
});

test('un média qui ne s’ouvre pas se dit, avec l’image où il manque', async ({ page }) => {
	const mene = await mener(page, { medias: { ...A_DESSINER.medias, autre: 'essai/absent.mp4' } });
	await expect.poll(mene.finies).toMatchObject([{ panne: expect.stringMatching(/^image 60 : .*Média illisible \(404\)/) }]);
	expect(await vus(page)).toEqual([false]);
	await expect.poll(() => mene.restes).toEqual([RIEN]);
});

test('sans encodeur, le secours envoie chaque image entière, dans l’ordre', async ({ page }) => {
	const mene = await mener(page, { materiel: true });
	await expect.poll(mene.finies, { timeout: 15_000 }).toMatchObject([{ images: IMAGES, panne: null }]);
	expect(mene.demandees().map(({ secours }) => secours)).toEqual([false, true]);
	expect(mene.envois.filter(({ octets }) => octets > 0)).toEqual(Array.from({ length: IMAGES }, (_, image) => ({ image, octets: 360 * 640 * 1.5 })));
	await expect.poll(() => mene.restes).toEqual([RIEN, RIEN]);
});

test('le secours ne se tente qu’une fois : raté lui aussi, il se dit', async ({ page }) => {
	const mene = await mener(page, { lacheA: 9, repondre: ({ image }) => (image === 3 ? 500 : 204) });
	await expect.poll(mene.finies).toMatchObject([{ panne: expect.stringContaining("Le moteur a refusé l'image 3 (500)") }]);
	expect(await vus(page)).toEqual([false, true]);
	await expect.poll(() => mene.restes).toEqual([RIEN, RIEN]);
});

test('un encodeur qui lâche après la dixième image ne fait pas tout recommencer', async ({ page }) => {
	const mene = await mener(page, { lacheA: 40 });
	await expect.poll(mene.finies).toMatchObject([{ panne: expect.stringMatching(/^image 40 : .*Codage impossible/) }]);
	expect(await vus(page)).toEqual([false]);
	await expect.poll(() => mene.restes).toEqual([RIEN]);
});

test('arrêté en plein dessin, le fil rend tout et ne dit rien au moteur', async ({ page }) => {
	let lacher = () => {};
	const attente = new Promise<void>((suite) => { lacher = suite; });
	const mene = await mener(page, { repondre: async () => { await attente; return 404; } });
	await expect.poll(() => mene.envois.length).toBe(1);
	await mene.annoncer({ type: 'travail', travail: travail({ type: 'arrete' }) });
	lacher();
	await expect.poll(() => mene.restes).toEqual([RIEN]);
	await expect.poll(() => page.workers()).toEqual([]);
	expect(mene.finies()).toEqual([]);
});
