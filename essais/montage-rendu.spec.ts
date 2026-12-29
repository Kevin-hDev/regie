// Le dessin et la lecture des images, dans un vrai navigateur. Celui des essais (Chromium 153 sans fenêtre) lit par WebCodecs le
// H.264, le VP9 et l'AV1, pas le HEVC ; il écrit le H.264 par le processeur : l'export peut donc s'essayer sans passer par le secours.
import type { CadragePlan } from '../ecrans/plateforme/contrat/CadragePlan.ts';
import { compterCeQuiReste, servir, type Reste } from './montageFichiers.ts';
import { expect, test } from './page.ts';

type Cadrage = typeof import('../ecrans/montage/cadrage.ts');
type LireMedia = typeof import('../ecrans/montage/lireMedia.ts');
type Peindre = typeof import('../ecrans/montage/peintre.ts');
type Points = Record<string, number[]>;

const droit: CadragePlan = { mode: 'tout_montrer', zoom: 1, rotation: 0, x: 0, y: 0, miroir: false, opacite: 1, coupe: { haut: 0, bas: 0, gauche: 0, droite: 0 } };
const [ROUGE, VERT, BLEU, BLANC, NOIR] = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 255], [0, 0, 0]];

test.beforeEach(async ({ page }) => {
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await compterCeQuiReste(page);
	await page.goto('/vide.html');
});

test('ce navigateur lit et écrit le H.264 par WebCodecs', async ({ page }) => {
	expect(await page.evaluate(async () => [
		(await VideoDecoder.isConfigSupported({ codec: 'avc1.64002a' })).supported,
		(await VideoEncoder.isConfigSupported({ codec: 'avc1.64002a', width: 1080, height: 1920, bitrate: 8e6, framerate: 30 })).supported,
	])).toEqual([true, true]);
});

test.describe('peintre', () => {
	/** Peint une mire (rouge, vert ; bleu, blanc) et rend les points demandés, en part du cadre. */
	const peindre = (page: import('@playwright/test').Page, cadrage: CadragePlan, points: Record<string, [number, number]>, fond: 'noir' | 'blanc' = 'noir', cadre = { l: 200, h: 400 }) =>
		page.evaluate(async ({ cadrage, points, fond, cadre }) => {
			const charger = (nom: string) => import(`/montage/${nom}.ts`);
			const [{ peintre }, calcul]: [Peindre, Cadrage] = await Promise.all([charger('peintre'), charger('cadrage')]);
			const mire = new OffscreenCanvas(320, 160);
			const dessin = mire.getContext('2d')!;
			for (const [couleur, x, y] of [['#f00', 0, 0], ['#0f0', 160, 0], ['#00f', 0, 80], ['#fff', 160, 80]] as const) { dessin.fillStyle = couleur; dessin.fillRect(x, y, 160, 80); }
			const image = await createImageBitmap(mire);
			const main = peintre(new OffscreenCanvas(cadre.l, cadre.h));
			main.peindre(fond, [{ couche: { plan: 'p', media: 'm', instantS: 0, opacite: cadrage.opacite, ...calcul.cadrage(cadrage, { l: 320, h: 160 }, cadre) }, image }]);
			image.close();
			const lus = new Uint8Array(cadre.l * cadre.h * 4);
			main.lire('rgba', lus);
			main.fermer();
			return Object.fromEntries(Object.entries(points).map(([nom, [x, y]]) => {
				const ici = (Math.floor(y * cadre.h) * cadre.l + Math.floor(x * cadre.l)) * 4;
				return [nom, [...lus.subarray(ici, ici + 3)]];
			}));
		}, { cadrage, points, fond, cadre }) as Promise<Points>;
	/** À un niveau près. */
	const verifier = (lus: Points, attendus: Points) => {
		for (const [nom, couleur] of Object.entries(attendus)) for (const [voie, valeur] of couleur.entries()) expect(Math.abs(lus[nom][voie] - valeur), `${nom} ${lus[nom]}`).toBeLessThanOrEqual(1);
	};

	test('Tout montrer : la mire au milieu, le fond autour', async ({ page }) => {
		const points = { hautGauche: [0.25, 0.4], hautDroite: [0.75, 0.4], basGauche: [0.25, 0.6], basDroite: [0.75, 0.6], dessus: [0.5, 0.36], dessous: [0.5, 0.64] } as const satisfies Record<string, [number, number]>;
		const mire = { hautGauche: ROUGE, hautDroite: VERT, basGauche: BLEU, basDroite: BLANC };
		verifier(await peindre(page, droit, { ...points }, 'blanc'), { ...mire, dessus: BLANC, dessous: BLANC });
		verifier(await peindre(page, droit, { ...points }, 'noir'), { ...mire, dessus: NOIR, dessous: NOIR });
	});

	test('tournée d’un quart, en miroir, coupée, décalée, à moitié transparente', async ({ page }) => {
		const coins: Record<string, [number, number]> = { hautGauche: [0.375, 0.375], hautDroite: [0.625, 0.375], basGauche: [0.375, 0.625], basDroite: [0.625, 0.625], bord: [0.5, 0.05] };
		verifier(await peindre(page, { ...droit, rotation: 90 }, coins), { hautGauche: BLEU, hautDroite: ROUGE, basGauche: BLANC, basDroite: VERT, bord: NOIR });
		verifier(await peindre(page, { ...droit, rotation: 90, miroir: true }, coins), { hautGauche: BLANC, hautDroite: VERT, basGauche: BLEU, basDroite: ROUGE });
		verifier(await peindre(page, { ...droit, mode: 'remplir', coupe: { haut: 0.5, bas: 0, gauche: 0.5, droite: 0 } }, coins), { hautGauche: BLANC, hautDroite: BLANC, basGauche: BLANC, basDroite: BLANC, bord: BLANC });
		verifier(await peindre(page, { ...droit, mode: 'remplir', x: 0.5, y: 0.25 }, coins), { hautGauche: ROUGE, hautDroite: ROUGE, basGauche: ROUGE, basDroite: ROUGE, bord: NOIR });
		verifier(await peindre(page, { ...droit, rotation: 90, opacite: 0.5 }, coins, 'blanc'), { hautGauche: [128, 128, 255], hautDroite: [255, 128, 128], basDroite: [128, 255, 128] });
	});

	test('le nv12 est la conversion BT.709 du rgba, et une taille fausse se refuse', async ({ page }) => {
		const { ecart, refus } = await page.evaluate(async () => {
			const { peintre } = await import(`/montage/${'peintre'}.ts`) as Peindre;
			const [l, h] = [64, 32];
			const points = new ImageData(l, h);
			// Des carrés de 2 × 2 : la couleur en est la moyenne, l'essai n'a pas à la refaire.
			for (let y = 0; y < h; y++) for (let x = 0; x < l; x++) { const [i, j] = [x >> 1, y >> 1]; points.data.set([i * 8, j * 16, (i * j * 7) % 256, 255], (y * l + x) * 4); }
			const image = await createImageBitmap(points);
			const main = peintre(new OffscreenCanvas(l, h));
			main.peindre('noir', [{ couche: { plan: 'p', media: 'm', instantS: 0, opacite: 1, matrice: [l, 0, 0, h, l / 2, h / 2], coupe: { x: 0, y: 0, l: 1, h: 1 } }, image }]);
			const [rgba, nv12] = [new Uint8Array(l * h * 4), new Uint8Array(l * h * 1.5)];
			main.lire('rgba', rgba);
			main.lire('nv12', nv12);
			let ecart = 0;
			for (let y = 0; y < h; y++) for (let x = 0; x < l; x++) {
				const [r, v, b] = rgba.subarray((y * l + x) * 4);
				const lumiere = 0.2126 * r + 0.7152 * v + 0.0722 * b;
				const attendus = [[y * l + x, 16 + (lumiere * 219) / 255], [l * h + (y >> 1) * l + (x & ~1), 128 + ((b - lumiere) / 1.8556 * 224) / 255], [l * h + (y >> 1) * l + (x | 1), 128 + ((r - lumiere) / 1.5748 * 224) / 255]];
				for (const [place, valeur] of attendus) ecart = Math.max(ecart, Math.abs(nv12[place] - valeur));
			}
			let refus = '';
			try { main.lire('nv12', new Uint8Array(10)); } catch (cause) { refus = (cause as Error).name; }
			return { ecart, refus };
		});
		expect(ecart).toBeLessThanOrEqual(2);
		expect(refus).toBe('RangeError');
	});

	test('une carte graphique perdue se dit', async ({ page }) => {
		expect(await page.evaluate(async () => {
			const { peintre } = await import(`/montage/${'peintre'}.ts`) as Peindre;
			const toile = document.createElement('canvas');
			const main = peintre(toile);
			toile.getContext('webgl2')!.getExtension('WEBGL_lose_context')!.loseContext();
			try { main.peindre('noir', []); return 'rien'; } catch (cause) { return (cause as Error).message; }
		})).toBe('La carte graphique ne répond plus');
	});
});

test.describe('lireMedia', () => {
	const lire = async (page: import('@playwright/test').Page, instants: number[], nom = 'longue.mp4') => page.evaluate(async ({ instants, nom }) => {
		const { ouvrirVideo } = await import(`/montage/${'lireMedia'}.ts`) as LireMedia;
		const petite = new OffscreenCanvas(16, 1).getContext('2d', { willReadFrequently: true })!;
		const rangDe = (image: VideoFrame) => {
			petite.drawImage(image, 0, 0, 16, 1);
			const { data } = petite.getImageData(0, 0, 16, 1);
			return [0, 1, 2, 3, 4, 5, 6, 7].reduce((somme, bande) => somme + (data[(bande * 2 + 1) * 4] > 128 ? 2 ** bande : 0), 0);
		};
		const media = await ouvrirVideo(`/essai/${nom}`);
		const rangs: number[] = [];
		for await (const image of media.suite(instants)) { rangs.push(rangDe(image!)); image!.close(); }
		const seules: number[] = [];
		for (const instantS of [0, 0.1 + 0.001, 2.5, 99]) { const image = (await media.imageA(instantS))!; seules.push(rangDe(image)); image.close(); }
		media.fermer();
		const apres = await media.imageA(0).then(() => 'lue', () => 'refusée');
		await new Promise((suite) => setTimeout(suite, 100));
		return { rangs, seules, apres, dureeS: media.dureeS, l: media.l, h: media.h, ...(window as unknown as Reste).reste() };
	}, { instants, nom });

	test('240 images lues sur 240, chacune la bonne, et rien ne reste ouvert', async ({ page }) => {
		const { demandes } = await servir(page);
		const lu = await lire(page, Array.from({ length: 240 }, (_, n) => n / 30 + 0.001));
		expect(lu.rangs).toEqual(Array.from({ length: 240 }, (_, n) => n));
		expect(demandes.length, 'servi en plusieurs morceaux').toBeGreaterThan(3);
		expect(lu).toMatchObject({ dureeS: 8, l: 360, h: 640, seules: [0, 3, 75, 239], apres: 'refusée', images: 0, decodeurs: 0 });
	});

	test('sans la place du morceau, une erreur, et pas une vidéo écourtée', async ({ page }) => {
		await servir(page, { sansPlace: true });
		await expect(lire(page, [0])).rejects.toThrow('Média illisible (206)');
	});

	test('avant sa première image, une vidéo montre la première', async ({ page }) => {
		await servir(page);
		expect(await lire(page, [0, 0.2, 0.51, 0.54], 'tardive.mp4')).toMatchObject({ rangs: [0, 0, 0, 1], seules: [0, 0, 60, 89] });
	});

	test('un fichier absent, sans image ou piégé se dit', async ({ page }) => {
		const { demandes } = await servir(page);
		await expect(lire(page, [0], 'piege.mp4')).rejects.toThrow('unsupported');
		expect(new Set(demandes)).toEqual(new Set(['piege.mp4']));
		await expect(lire(page, [0], 'absent.mp4')).rejects.toThrow('Média illisible (404)');
		await expect(lire(page, [0], 'son-seul.mp4')).rejects.toThrow('Aucune image lisible dans ce média');
		expect(await page.evaluate(() => (window as unknown as Reste).reste())).toEqual({ textures: 0, images: 0, decodeurs: 0 });
	});

	test('une vidéo tournée au téléphone se redresse ; une photo garde sa transparence', async ({ page }) => {
		await servir(page);
		const { coins, taille, photo } = await page.evaluate(async () => {
			const { ouvrirVideo, ouvrirPhoto } = await import(`/montage/${'lireMedia'}.ts`) as LireMedia;
			const media = await ouvrirVideo('/essai/couchee.mp4');
			const image = (await media.imageA(0))!;
			const dessin = new OffscreenCanvas(image.displayWidth, image.displayHeight).getContext('2d')!;
			dessin.drawImage(image, 0, 0);
			const [l, h] = [image.displayWidth, image.displayHeight];
			const point = (x: number, y: number) => [...dessin.getImageData(x * l, y * h, 1, 1).data.subarray(0, 3)].map((voie) => (voie > 128 ? 1 : 0)).join('');
			const coins = [point(0.25, 0.25), point(0.75, 0.25), point(0.25, 0.75), point(0.75, 0.75)];
			image.close();
			media.fermer();
			const lue = await ouvrirPhoto('/essai/photo.png');
			const feuille = new OffscreenCanvas(lue.width, lue.height).getContext('2d')!;
			feuille.drawImage(lue, 0, 0);
			const photo = [lue.width, lue.height, feuille.getImageData(100, 200, 1, 1).data[3], feuille.getImageData(300, 200, 1, 1).data[3]];
			lue.close();
			return { coins, taille: [media.l, media.h, l, h], photo };
		});
		expect(taille).toEqual([180, 320, 180, 320]);
		// Rouge, vert ; bleu, blanc, tournés d'un quart vers la gauche.
		expect(coins).toEqual(['010', '111', '100', '001']);
		expect(photo).toEqual([400, 400, 255, 0]);
		expect(await page.evaluate(() => (window as unknown as Reste).reste())).toEqual({ textures: 0, images: 0, decodeurs: 0 });
	});
});
