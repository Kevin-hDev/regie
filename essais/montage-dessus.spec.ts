// Ce que le peintre fait des transitions, des couleurs, du mouvement, de ce qui est posé dessus et des sous-titres, lu point par point.
import path from 'node:path';
import type { Page } from '@playwright/test';
import { MONTAGE_NEUTRE } from '../ecrans/montage/neutre.ts';
import type { ContenuDessus } from '../ecrans/plateforme/contrat/ContenuDessus.ts';
import type { Dessus } from '../ecrans/plateforme/contrat/Dessus.ts';
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import type { Plan } from '../ecrans/plateforme/contrat/Plan.ts';
import type { SorteTransition } from '../ecrans/plateforme/contrat/SorteTransition.ts';
import type { StyleTexte } from '../ecrans/plateforme/contrat/StyleTexte.ts';
import { plan } from './montage/film.ts';
import type { Boite, Point, Vue } from './montage/dessin.ts';
import { compterCeQuiReste, type Reste } from './montageFichiers.ts';
import { expect, test } from './page.ts';

type Dessin = typeof import('./montage/dessin.ts');
const DESSIN = `/@fs${path.resolve('essais/montage/dessin.ts')}`;
const [ROUGE, VERT, BLEU, BLANC, NOIR] = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 255], [0, 0, 0]];
const LETTRES: StyleTexte = { police: 'inter', gras: true, taille: 160, couleur: '#ffffff', contour: null, fond: null, alignement: 'centre', largeur: 0.9 };

test.beforeEach(async ({ page }) => {
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await compterCeQuiReste(page);
	await page.goto('/vide.html');
});
test.afterEach(async ({ page }) => {
	expect(await page.evaluate(() => (window as unknown as Reste).reste()), 'tout est rendu').toEqual({ textures: 0, images: 0, decodeurs: 0 });
});

const dessiner = (page: Page, montage: Montage, instants: number[], points: Point[] = [[0.02, 0.02]]): Promise<Vue[]> =>
	page.evaluate(async ({ lieu, montage, instants, points }) => (await import(lieu) as Dessin).dessiner(montage, instants, points), { lieu: DESSIN, montage, instants, points });
/** Des plans de deux secondes, chacun d'une couleur ou d'une mire (`dessin.ts`), et ce qu'on pose dessus. */
function montage(plans: [media: string, suite?: Partial<Plan>][], suite: Partial<Montage> = {}): Montage {
	const dessus = suite.dessus ?? [];
	const ids = new Set([...plans.map(([media]) => media), ...dessus.flatMap(({ contenu }) => (contenu.sorte === 'media' ? [contenu.media] : []))]);
	return {
		...MONTAGE_NEUTRE, video: 'tomates',
		medias: [...ids].map((id) => ({ id, nom: id, origine: { type: 'bibliotheque' }, genre: 'image', mesures: { duree_s: 0, largeur: 270, hauteur: 480, images_par_s: null, codec_video: null, codec_son: null } })),
		plans: plans.map(([media, un], rang) => plan(`p${rang}`, media, 0, 2, un)), ...suite,
	};
}
const pose = (contenu: ContenuDessus, suite: Partial<Dessus> = {}): Dessus => ({ id: 'un', debut_s: 0, duree_s: 2, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu, ...suite });
const texte = (dit: string, style: Partial<StyleTexte> = {}): ContenuDessus => ({ sorte: 'texte', texte: dit, style: { ...LETTRES, ...style } });
const media = (id: string, largeur: number): ContenuDessus => ({ sorte: 'media', media: id, depart_s: 0, largeur });

const egaux = (lus: number[][], attendus: number[][], marge = 2) => {
	for (const [rang, attendu] of attendus.entries()) for (const [voie, valeur] of attendu.entries()) expect(Math.abs(lus[rang][voie] - valeur), `point ${rang} : ${lus[rang]} au lieu de ${attendu}`).toBeLessThanOrEqual(marge);
};
const cadree = (boite: Boite | null, attendue: Boite, marge = 0.006) => {
	for (const bord of ['g', 'h', 'd', 'b'] as const) expect(Math.abs(boite![bord] - attendue[bord]), `${bord} : ${JSON.stringify(boite)}`).toBeLessThanOrEqual(marge);
};

test.describe('transitions', () => {
	/** De la mire à la même mire en miroir : on voit d'où vient chaque point. Lus à un quart, à la moitié, aux trois quarts. */
	const POINTS: Point[] = [[0.1, 0.1], [0.4, 0.1], [0.6, 0.1], [0.9, 0.1], [0.45, 0.45], [0.55, 0.55]];
	const passer = async (page: Page, sorte: SorteTransition) => {
		const miroir = { cadrage: { ...plan('', '', 0, 0).cadrage, miroir: true } };
		const vues = await dessiner(page, montage([['mire', { transition: { sorte, duree_s: 1 } }], ['mire', miroir]]), [1.49, 1.5, 1.75, 2, 2.25, 2.499, 2.51], POINTS);
		const [avant, debut, quart, moitie, troisQuarts, fin, apres] = vues.map(({ points }) => points);
		// Elle part du premier plan entier et finit sur le second, sans à-coup.
		egaux(avant, [ROUGE, ROUGE, VERT, VERT, ROUGE, BLANC]);
		egaux(debut, avant);
		egaux(apres, [VERT, VERT, ROUGE, ROUGE, VERT, BLEU]);
		egaux(fin, apres, 4);
		return { quart, moitie, troisQuarts };
	};
	const MI = [127.5, 127.5, 0];

	test('fondu : les deux se mêlent', async ({ page }) => {
		const { quart, moitie } = await passer(page, 'fondu');
		egaux(moitie, [MI, MI, MI, MI, MI, [127.5, 127.5, 255]]);
		egaux(quart, [[191, 64, 0], [191, 64, 0], [64, 191, 0]]);
	});
	test('glisser : le suivant entre par la droite et pousse l’autre', async ({ page }) => {
		const { moitie, quart } = await passer(page, 'glisser');
		egaux(moitie, [VERT, VERT, VERT, VERT, VERT, BLANC]);
		egaux(quart, [ROUGE, VERT, VERT, VERT]);
	});
	test('volet : un bord droit découvre le suivant', async ({ page }) => {
		const { quart, moitie, troisQuarts } = await passer(page, 'volet');
		egaux(quart, [ROUGE, ROUGE, VERT, ROUGE]);
		egaux(moitie, [ROUGE, ROUGE, ROUGE, ROUGE]);
		egaux(troisQuarts, [ROUGE, VERT, ROUGE, ROUGE]);
	});
	test('zoom : le premier grossit, puis le suivant paraît', async ({ page }) => {
		const { quart, moitie } = await passer(page, 'zoom');
		egaux(quart, [ROUGE, ROUGE, VERT, VERT]);
		// Assez grossi pour qu'on ne voie plus que le centre : une croix.
		egaux(moitie, [ROUGE, ROUGE, VERT, VERT]);
	});
	test('flou : les bords se brouillent en se mêlant', async ({ page }) => {
		await passer(page, 'flou');
		const [net, brouille] = await dessiner(page, montage([['cible', { transition: { sorte: 'flou', duree_s: 1 } }], ['cible']]), [1.4, 2], [[0.5, 0.5], [0.24, 0.5], [0.26, 0.5]]);
		egaux(net.points, [BLANC, NOIR, BLANC]);
		egaux(brouille.points, [BLANC]);
		for (const rang of [1, 2]) { expect(brouille.points[rang][0]).toBeGreaterThan(40); expect(brouille.points[rang][0]).toBeLessThan(215); }
	});
	test('cercle : rond, il s’ouvre du centre et atteint les coins à la fin', async ({ page }) => {
		const { quart } = await passer(page, 'cercle');
		egaux(quart, [ROUGE, ROUGE, VERT, VERT, VERT, BLEU]);
		const [{ boite }] = await dessiner(page, montage([['noir', { transition: { sorte: 'cercle', duree_s: 1 } }], ['bleu']]), [1.75]);
		expect((boite!.d - boite!.g) * 270, 'aussi large que haut').toBeCloseTo((boite!.b - boite!.h) * 480, -1);
		expect(Math.abs((boite!.d - boite!.g) * 270 - (boite!.b - boite!.h) * 480)).toBeLessThanOrEqual(3);
	});
	test('chaque plan y garde son cadrage et ses couleurs, et ce qui est dessus ne bouge pas', async ({ page }) => {
		const [{ points }] = await dessiner(page, montage(
			[['rouge', { transition: { sorte: 'volet', duree_s: 1 }, cadrage: { ...plan('', '', 0, 0).cadrage, mode: 'tout_montrer', zoom: 0.5 } }], ['gris', { couleurs: { lumiere: 1, contraste: 0, saturation: 0 } }]],
			{ dessus: [pose(media('bleu', 0.2), { duree_s: 4 })], format: { ...MONTAGE_NEUTRE.format, fond: 'blanc' } },
		), [2], [[0.35, 0.3], [0.1, 0.1], [0.9, 0.1], [0.5, 0.5]]);
		egaux(points, [ROUGE, BLANC, [227.5, 227.5, 227.5], BLEU]);
	});
});

test('lumière, contraste et saturation, sur la couleur affichée, même à moitié transparente', async ({ page }) => {
	const regler = async (id: string, couleurs: Partial<Plan['couleurs']>, opacite = 1) => {
		const neutre = plan('', '', 0, 0);
		return (await dessiner(page, montage([[id, { couleurs: { ...neutre.couleurs, ...couleurs }, cadrage: { ...neutre.cadrage, opacite } }]]), [0]))[0].points;
	};
	// Le gris vaut 100 sur 255.
	egaux(await regler('gris', { lumiere: 0.5 }), [[163.75, 163.75, 163.75]]);
	egaux(await regler('gris', { contraste: 1 }), [[72.5, 72.5, 72.5]]);
	egaux(await regler('gris', { contraste: -1 }), [[127.5, 127.5, 127.5]]);
	egaux(await regler('gris', { lumiere: -1 }), [NOIR]);
	egaux(await regler('rouge', { saturation: -1 }), [[54, 54, 54]]);
	egaux(await regler('rouge', { saturation: -0.5 }), [[154.5, 27, 27]]);
	egaux(await regler('bleu', { lumiere: 0.2, contraste: 0.5, saturation: 0.3 }), [[0, 0, 255]]);
	egaux(await regler('gris', { lumiere: 0.5 }, 0.5), [[82, 82, 82]]);
	egaux(await regler('voile', { lumiere: 1 }), [[64, 128, 64]]);
});

test('un mouvement grossit l’image du début à la fin du plan', async ({ page }) => {
	const vues = await dessiner(page, montage([['cible', { mouvement: { de: 1, a: 1.6 } }]]), [0, 1, 1.999]);
	for (const [rang, demi] of [0.25, 0.325, 0.4].entries()) cadree(vues[rang].boite, { g: 0.5 - demi, h: 0.5 - demi, d: 0.5 + demi, b: 0.5 + demi });
});

test.describe('ce qui est posé dessus', () => {
	test('une image : sa place, sa largeur, son sens, son opacité, son ordre', async ({ page }) => {
		const voir = async (...dessus: Dessus[]) => (await dessiner(page, montage([['noir']], { dessus }), [1], [[0.02, 0.02], [0.75, 0.25], [0.7, 0.2], [0.8, 0.2]]))[0];
		cadree((await voir(pose(media('rouge', 0.3), { x: 0.25, y: -0.25 }))).boite, { g: 0.6, h: 0.1, d: 0.9, b: 0.4 });
		// Un quart de tour dans le sens des aiguilles : le bleu, en bas à gauche, monte en haut à gauche.
		const tournee = await voir(pose(media('mire', 0.3), { x: 0.25, y: -0.25, rotation: 90 }));
		egaux(tournee.points.slice(2), [BLEU, ROUGE]);
		cadree(tournee.boite, { g: 0.75 - (0.15 * 480) / 270, h: 0.25 - (0.15 * 270) / 480, d: 1, b: 0.25 + (0.15 * 270) / 480 });
		egaux((await voir(pose(media('rouge', 0.3), { x: 0.25, y: -0.25, opacite: 0.5 }))).points.slice(1), [[127.5, 0, 0]]);
		const [dessous, dessus] = [pose(media('rouge', 0.3), { x: 0.25, y: -0.25 }), pose(media('bleu', 0.1), { x: 0.25, y: -0.25 })];
		egaux((await voir(dessous, dessus)).points.slice(1, 2), [BLEU]);
		egaux((await voir(dessus, dessous)).points.slice(1, 2), [ROUGE]);
	});

	test('un texte : centré sur sa place, tourné, à moitié transparent, avec son fond', async ({ page }) => {
		const voir = async (suite: Partial<Dessus>, style: Partial<StyleTexte> = {}) => (await dessiner(page, montage([['noir']], { dessus: [pose(texte('HHHH', { fond: { couleur: '#ff0000', opacite: 1 }, ...style }), suite)] }), [1], [[0.02, 0.02], [0.5, 0.26]]))[0];
		const { boite, points } = await voir({ y: -0.2 });
		// 1,2 fois la taille, plus deux marges de 0,2.
		const demi = (1.6 * 160) / 1920 / 2;
		expect(boite!.g + boite!.d).toBeCloseTo(1, 1);
		cadree(boite, { ...boite!, h: 0.3 - demi, b: 0.3 + demi });
		egaux(points.slice(1), [ROUGE]);
		const debout = (await voir({ rotation: 90 })).boite!;
		cadree(debout, { g: 0.5 - (demi * 480) / 270, d: 0.5 + (demi * 480) / 270, h: 0.5 - ((boite!.d - boite!.g) * 270) / 480 / 2, b: 0.5 + ((boite!.d - boite!.g) * 270) / 480 / 2 }, 0.01);
		egaux((await voir({ y: -0.2, opacite: 0.5 })).points.slice(1), [[127.5, 0, 0]]);
		egaux((await voir({ y: -0.2 }, { fond: { couleur: '#ff0000', opacite: 0.5 } })).points.slice(1), [[127.5, 0, 0]]);
	});

	test('arriver et partir : fondu, zoom, glissé', async ({ page }) => {
		const voir = (animation: Dessus['arrivee']) => dessiner(page, montage([['noir']], { dessus: [pose(media('rouge', 0.4), { debut_s: 0.5, duree_s: 1, arrivee: animation, depart: animation })] }), [0.65, 1, 1.35], [[0.02, 0.02], [0.5, 0.5]]);
		const opaque = 255 * (1 - 0.5 ** 3);
		for (const animation of ['fondu', 'zoom', 'glisser'] as const) {
			const [arrive, la, part] = await voir(animation);
			egaux(la.points, [NOIR, ROUGE]);
			for (const { points } of [arrive, part]) egaux(points, [NOIR, [opaque, 0, 0]]);
			cadree(la.boite, { g: 0.3, h: 0.3, d: 0.7, b: 0.7 });
			const [demi, baisse] = [animation === 'zoom' ? 0.2 * (0.8 + 0.2 * (1 - 0.5 ** 3)) : 0.2, animation === 'glisser' ? 0.04 * 0.5 ** 3 : 0];
			for (const { boite } of [arrive, part]) cadree(boite, { g: 0.5 - demi, h: 0.5 - demi + baisse, d: 0.5 + demi, b: 0.5 + demi + baisse });
		}
		const [debut] = await dessiner(page, montage([['noir']], { dessus: [pose(texte('HHHH'), { arrivee: 'glisser' })] }), [0.05]);
		const [pose_] = await dessiner(page, montage([['noir']], { dessus: [pose(texte('HHHH'))] }), [1]);
		expect(debut.boite!.h).toBeGreaterThan(pose_.boite!.h + 0.01);
	});

	test('cent textes l’un après l’autre ne gardent pas cent images', async ({ page }) => {
		const plus = await page.evaluate(async ({ lieu, montage }) => {
			let plus = 0;
			const { createTexture } = WebGL2RenderingContext.prototype;
			WebGL2RenderingContext.prototype.createTexture = function () { const une = createTexture.call(this); plus = Math.max(plus, (window as unknown as Reste).reste().textures); return une; };
			await (await import(lieu) as Dessin).dessiner(montage, Array.from({ length: 100 }, (_, n) => n * 0.02 + 0.001));
			return plus;
		}, { lieu: DESSIN, montage: montage([['noir']], { dessus: Array.from({ length: 100 }, (_, n) => pose(texte(`Rang ${n}`), { id: `t${n}`, debut_s: n * 0.02, duree_s: 0.02 })) }) });
		expect(plus).toBeGreaterThan(30);
		expect(plus).toBeLessThanOrEqual(45);
	});
});

test('les sous-titres : au-dessus de tout, à leur hauteur, mot par mot quand on le demande', async ({ page }) => {
	const mots = ['Un', 'rang', 'de', 'radis'].map((dit, rang) => ({ texte: dit, debut_s: 0.2 + rang * 0.4, fin_s: 0.5 + rang * 0.4 }));
	const dits = (mot_par_mot: boolean, fond: StyleTexte['fond']): Montage => montage([['bleu']], {
		dessus: [pose(media('noir', 1))],
		sous_titres: { style: { ...LETTRES, taille: 120, fond }, hauteur: 0.2, mot_par_mot, medias: [{ media: 'bleu', phrases: [{ id: 'p', debut_s: 0.2, fin_s: 1.8, corrigee: false, mots }] }] },
	});
	const instants = [0.1, 0.3, 0.7, 1.1, 1.5, 1.9];
	const [avant, ...reste] = await dessiner(page, dits(false, { couleur: '#ff0000', opacite: 1 }), instants);
	expect([avant.boite, reste.at(-1)!.boite]).toEqual([null, null]);
	const lignes = Math.round(((reste[0].boite!.b - reste[0].boite!.h) * 1920 - 0.4 * 120) / (1.2 * 120));
	cadree(reste[0].boite, { ...reste[0].boite!, b: 0.8, h: 0.8 - ((lignes * 1.2 + 0.4) * 120) / 1920 });
	const vus = (await dessiner(page, dits(true, null), instants)).slice(1, 5);
	expect(vus.map(({ encre }) => encre)).toEqual([...vus.map(({ encre }) => encre)].sort((a, b) => a - b));
	expect(vus[0].encre).toBeLessThan(vus[3].encre / 3);
	// Un mot déjà dit ne bouge plus : la première lettre reste au même endroit.
	for (const { boite } of vus) expect(Math.abs(boite!.g - vus[0].boite!.g)).toBeLessThan(lignes > 1 ? 1 : 0.004);
	const [entier] = (await dessiner(page, dits(false, null), [0.3]));
	expect(entier.encre).toBe(vus[3].encre);
});

test('sans défaut : cinq cents caractères, un mot sans fin, chinois, russe, emoji, une transition plus longue que ses plans', async ({ page }) => {
	const longs = ['Semer clair, puis éclaircir. '.repeat(18).slice(0, 500), 'Anticonstitutionnellement'.repeat(6), '春天在花園裡種番茄，然後每天澆水。', 'Поливайте помидоры утром', 'Récolte 🍅🌱 du jour'];
	for (const dit of longs) {
		const [{ boite, encre }] = await dessiner(page, montage([['noir']], { dessus: [pose(texte(dit, { taille: 48 }))] }), [1]);
		expect(encre, dit.slice(0, 20)).toBeGreaterThan(200);
		expect(boite!.g, dit.slice(0, 20)).toBeGreaterThan(0.04);
		expect(boite!.d).toBeLessThan(0.96);
	}
	const bref = { duree_s: 0.2, transition: { sorte: 'fondu' as const, duree_s: 2 } };
	const vues = await dessiner(page, montage([['rouge', bref], ['bleu', bref], ['rouge', { duree_s: 0.2 }]]), [0, 0.1, 0.2, 0.299, 0.3, 0.4, 0.5, 0.599]);
	egaux(vues.map(({ points }) => points[0]), [ROUGE, ROUGE, [127.5, 0, 127.5], [1, 0, 254], BLEU, [127.5, 0, 127.5], ROUGE, ROUGE], 4);
});
