// L'export et les images pour une IA montrent ce que montrait l'aperçu : transitions, textes, vitesses, vidéos posées dessus.
import path from 'node:path';
import type { ExportEnCours } from '../ecrans/plateforme/contrat/ExportEnCours.ts';
import type { VersLeFil } from '../ecrans/montage/export/travail.ts';
import type { Essai } from './montage/page.tsx';
import { RICHE } from './montage/riche.ts';
import { compterCeQuiReste, servir, type Reste } from './montageFichiers.ts';
import { expect, test } from './page.ts';

declare const [essai, reste]: [Essai, Reste['reste']];
type Module<T extends string> = T extends 'images' ? typeof import('../ecrans/montage/images.ts') : T extends 'peintre' ? typeof import('../ecrans/montage/peintre.ts') : T extends 'chargerPolices' ? typeof import('../ecrans/montage/chargerPolices.ts') : typeof import('../ecrans/montage/export/images.ts');

const PAGE = `/@fs${path.resolve('essais/montage/page.html')}`;
const medias = Object.fromEntries(Object.entries(RICHE.medias).map(([id, { legere }]) => [id, `/essai/${legere}`]));
/** Deux images par seconde : dix instants, d'un bout à l'autre, dont trois pendant une transition. */
const VOULU: ExportEnCours = { montage: RICHE.montage, medias, largeur: 1080, hauteur: 1920, images_par_s: 2, images: 10, debit: 8_000_000, codec: 'avc1.64002a', instants: null };

test.beforeEach(async ({ page }) => {
	await compterCeQuiReste(page);
	await servir(page);
	await page.goto(PAGE);
});

test('dix instants : l’export et les images pour une IA égalent l’aperçu', async ({ page }) => {
	test.setTimeout(180_000);
	const recues = new Map<string, Buffer[]>();
	await page.route('**/envoi/*', async (route) => {
		const { pathname, searchParams } = new URL(route.request().url());
		const octets = route.request().postDataBuffer();
		const cle = pathname.endsWith('film') ? `film-${searchParams.get('i')}` : path.basename(pathname);
		if (octets?.length) recues.set(cle, [...(recues.get(cle) ?? []), octets]);
		await route.fulfill({ status: 204 });
	});
	await page.route('**/recue/*', (route) => route.fulfill({ body: Buffer.concat(recues.get(path.basename(route.request().url())) ?? []) }));

	const exporter = (voulu: ExportEnCours, nom: string) => page.evaluate(({ voulu, medias, nom }) => new Promise((fin) => {
		const fil = new Worker('/montage/export/travail.ts?worker_file&type=module', { type: 'module' });
		fil.onmessage = ({ data }) => { fil.terminate(); fin(data); };
		fil.postMessage({ quoi: 'commencer', export: voulu, medias, adresse: `/envoi/${nom}`, secours: true } satisfies VersLeFil);
	}), { voulu, medias, nom });
	expect(await exporter(VOULU, 'film')).toEqual({ quoi: 'fini', images: 10 });
	for (const t of [1.5, 3.5]) expect(await exporter({ ...VOULU, images: 1, instants: [t] }, `ia-${t * 2}`)).toEqual({ quoi: 'fini', images: 1 });

	const { film, ia } = await page.evaluate(async ({ montage, medias }) => {
		const charger = <T extends 'images' | 'peintre' | 'chargerPolices'>(nom: T): Promise<Module<T>> => import(`/montage/${nom}.ts`);
		const [{ images }, { peintre }, { chargerPolicesDe }] = await Promise.all([charger('images'), charger('peintre'), charger('chargerPolices')]);
		await chargerPolicesDe(montage);
		const [l, h] = [1080, 1920];
		const main = peintre(new OffscreenCanvas(l, h));
		const apercu = new Uint8Array(l * h * 4);
		let peint = (_: void) => {};
		const vues = images({ montage, cadre: { l, h }, adresse: (id) => medias[id] }, ({ montage: { format } }, couches) => { main.peindre(format.fond, couches); peint(); }, (cause) => { throw cause; });
		const recue = async (nom: string) => new Uint8Array(await (await fetch(`/recue/${nom}`)).arrayBuffer());
		/** Une image NV12, BT.709 et plage limitée, redevenue des couleurs. */
		const couleurs = (nv12: Uint8Array, x: number, y: number) => {
			const teinte = l * h + (y >> 1) * l + (x & ~1);
			const [Y, u, v] = [(nv12[y * l + x] - 16) * 255 / 219, (nv12[teinte] - 128) * 255 / 224, (nv12[teinte + 1] - 128) * 255 / 224];
			return [Y + 1.5748 * v, Y - 0.1873 * u - 0.4681 * v, Y + 1.8556 * u].map((voie) => Math.max(0, Math.min(255, voie)));
		};
		const ecart = (lire: (x: number, y: number) => ArrayLike<number>) => {
			let somme = 0;
			for (let y = 0; y < h; y++) for (let x = 0; x < l; x++) { const lue = lire(x, y); for (let voie = 0; voie < 3; voie++) somme += Math.abs(lue[voie] - apercu[(y * l + x) * 4 + voie]); }
			return somme / (l * h * 3);
		};
		const [film, ia]: [number[], number[]] = [[], []];
		for (let n = 0; n < 10; n++) {
			await new Promise<void>((suite) => { peint = suite; vues.viser(n * 15); });
			main.lire('rgba', apercu);
			const nv12 = await recue(`film-${n}`);
			film.push(ecart((x, y) => couleurs(nv12, x, y)));
			if (n !== 3 && n !== 7) continue;
			const photo = await createImageBitmap(new Blob([await recue(`ia-${n}`)]));
			const feuille = new OffscreenCanvas(photo.width, photo.height).getContext('2d')!;
			feuille.drawImage(photo, 0, 0);
			const { data } = feuille.getImageData(0, 0, l, h);
			ia.push(ecart((x, y) => data.subarray((y * l + x) * 4)));
		}
		vues.fermer();
		main.fermer();
		return { film, ia };
	}, { montage: RICHE.montage, medias });
	console.log(`écart moyen sur 255, aperçu et export : ${film.map((un) => un.toFixed(2)).join(' ')} ; aperçu et image pour une IA : ${ia.map((un) => un.toFixed(2)).join(' ')}`);
	expect(Math.max(...film)).toBeLessThan(2);
	expect(Math.max(...ia)).toBeLessThan(2);
	expect(new Set(film).size, 'dix images différentes').toBe(10);
});

test('l’export ne garde ouvert que ce qui se voit, et rend tout, même arrêté en route', async ({ page }) => {
	const lu = await page.evaluate(async ({ voulu, medias }) => {
		const { images }: Module<'export'> = await import(`/montage/export/${'images'}.ts`);
		const parcourir = async (jusqua: number) => {
			let [vues, plus] = [0, 0];
			for await (const couches of images({ ...voulu, images_par_s: 30, images: 162 }, medias)) {
				if (couches.some(({ couche, image }) => couche.sorte === 'image' && image === null)) throw new Error('Une image manque');
				vues += 1;
				plus = Math.max(plus, reste().decodeurs);
				if (vues === jusqua) break;
			}
			await new Promise((suite) => { setTimeout(suite, 200); });
			return { vues, plus, ...reste() };
		};
		return [await parcourir(162), await parcourir(70)];
	}, { voulu: VOULU, medias });
	const rien = { textures: 0, images: 0, decodeurs: 0 };
	expect(lu).toMatchObject([{ vues: 162, ...rien }, { vues: 70, ...rien }]);
	// Deux plans et deux vidéos posées dessus.
	expect(lu[0].plus).toBeLessThanOrEqual(4);
});

test('lu d’un bout à l’autre, puis retiré : ni panne ni oubli', async ({ page }) => {
	await page.evaluate((vu) => essai.monter(vu), RICHE);
	await page.waitForFunction(() => essai.lecteur?.pret);
	await page.getByRole('button', { name: 'Lire' }).click();
	await page.waitForFunction(() => !essai.lecteur.lecture && essai.lecteur.instant() > 5);
	expect(await page.evaluate(() => [essai.lecteur.panne, essai.lecteur.instant()])).toEqual([false, 5.4]);
	await page.evaluate(() => essai.retirer());
	await expect.poll(() => page.evaluate(() => reste())).toEqual({ textures: 0, images: 0, decodeurs: 0 });
});
