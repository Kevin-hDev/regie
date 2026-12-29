// L'écriture d'un texte, lue point par point dans un vrai navigateur, avec les vraies polices.
import type { StyleTexte } from '../ecrans/plateforme/contrat/StyleTexte.ts';
import type { Page } from '@playwright/test';
import { expect, test } from './page.ts';

type Ecriture = typeof import('../ecrans/montage/ecriture.ts');
type Polices = typeof import('../ecrans/montage/chargerPolices.ts');
type Boite = { g: number; h: number; d: number; b: number };
type Lue = { mesure: { largeur: number; hauteur: number }; place: { largeur: number; hauteur: number }; image: [number, number]; /** L'encre, en points de l'image. */ encre: Boite | null; /** De la première à la dernière rangée d'encre, par ligne écrite. */ lignes: Boite[] };

const style: StyleTexte = { police: 'inter', gras: true, taille: 64, couleur: '#ffffff', contour: null, fond: null, alignement: 'gauche', largeur: 0.8 };
const debout = { largeur: 1080, hauteur: 1920 };

test.beforeEach(async ({ page }) => {
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await page.goto('/vide.html');
});

const lire = (page: Page, texte: string, change: Partial<StyleTexte> = {}, cadre = debout, vus?: number): Promise<Lue> =>
	page.evaluate(async ({ texte, style, cadre, vus }) => {
		const charger = (nom: string) => import(`/montage/${nom}.ts`);
		const [{ chargerPolice }, { ecrire, emprise, mesurer }]: [Polices, Ecriture] = await Promise.all([charger('chargerPolices'), charger('ecriture')]);
		await Promise.all(['inter', 'noto-sans-tc', style.police].map((cle) => chargerPolice(cle)));
		const image = ecrire(texte, style, cadre, vus);
		const { data } = image.getContext('2d')!.getImageData(0, 0, image.width, image.height);
		const boite = (de: number, a: number) => {
			const rendue = { g: Infinity, h: Infinity, d: -1, b: -1 };
			for (let y = de; y < a; y++) for (let x = 0; x < image.width; x++) if (data[(y * image.width + x) * 4 + 3] > 40) { rendue.g = Math.min(rendue.g, x); rendue.h = Math.min(rendue.h, y); rendue.d = Math.max(rendue.d, x); rendue.b = y; }
			return rendue.b === -1 ? null : rendue;
		};
		const [place, mesure] = [emprise(texte, style, cadre), mesurer(texte, style, cadre)];
		const hauteLigne = (1.2 * style.taille * Math.min(cadre.largeur, cadre.hauteur)) / 1080;
		const [combien, haut] = [Math.round((mesure.hauteur * cadre.hauteur) / hauteLigne), (image.height - mesure.hauteur * cadre.hauteur) / 2];
		const lignes = image.width === place.largeur && !style.fond ? Array.from({ length: combien }, (_, rang) => boite(Math.round(haut + rang * hauteLigne), Math.round(haut + (rang + 1) * hauteLigne))) : [];
		return { mesure, place, image: [image.width, image.height], encre: boite(0, image.height), lignes: lignes.filter((une) => une !== null) } as Lue;
	}, { texte, style: { ...style, ...change }, cadre, vus });

/** Rien n'est tranché : l'encre ne touche aucun bord de son image. */
const entier = ({ encre, image }: Lue) => { expect(encre).not.toBeNull(); expect([encre!.g > 0, encre!.h > 0, encre!.d < image[0] - 1, encre!.b < image[1] - 1]).toEqual([true, true, true, true]); };

test('un texte passe à la ligne dans sa largeur, aux mêmes mots à toutes les tailles de cadre', async ({ page }) => {
	const phrase = 'Récolte dès que la boule sort un peu de la terre.';
	const lue = await lire(page, phrase);
	entier(lue);
	expect(lue.lignes).toHaveLength(2);
	expect(lue.mesure.largeur).toBeLessThanOrEqual(0.8);
	expect(lue.mesure.hauteur * 1920).toBeCloseTo(2 * 1.2 * 64, 3);
	// L'encre va d'un bord à l'autre de ce que `mesurer` annonce, aux approches des lettres près.
	expect(Math.abs(lue.encre!.d - lue.encre!.g - lue.mesure.largeur * 1080)).toBeLessThan(12);
	for (const cote of [180, 720, 2160]) {
		const autre = await lire(page, phrase, {}, { largeur: cote, hauteur: (cote * 16) / 9 });
		expect(autre.mesure.largeur).toBeCloseTo(lue.mesure.largeur, 6);
		expect(autre.mesure.hauteur).toBeCloseTo(lue.mesure.hauteur, 6);
		expect(autre.image[0] % 2).toBe(0);
	}
	expect((await lire(page, phrase, { largeur: 0.3 })).lignes.length).toBeGreaterThan(4);
});

test('gauche, centre et droite', async ({ page }) => {
	const [gauche, centre, droite] = [await lire(page, 'Un deux trois\nIl', { alignement: 'gauche' }), await lire(page, 'Un deux trois\nIl', { alignement: 'centre' }), await lire(page, 'Un deux trois\nIl', { alignement: 'droite' })];
	const milieu = ({ g, d }: Boite) => (g + d) / 2;
	expect(Math.abs(gauche.lignes[1].g - gauche.lignes[0].g)).toBeLessThan(6);
	expect(Math.abs(milieu(centre.lignes[1]) - milieu(centre.lignes[0]))).toBeLessThan(6);
	expect(Math.abs(droite.lignes[1].d - droite.lignes[0].d)).toBeLessThan(6);
	expect(centre.lignes[1].g - gauche.lignes[1].g).toBeGreaterThan(100);
	expect(droite.lignes[1].g - centre.lignes[1].g).toBeGreaterThan(100);
});

test('le fond arrondi, ses marges et son opacité ; le contour sous les lettres', async ({ page }) => {
	const points = (change: Partial<StyleTexte>, demandes: Record<string, [number, number]>) => page.evaluate(async ({ style, demandes }) => {
		const charger = (nom: string) => import(`/montage/${nom}.ts`);
		const [{ chargerPolice }, { ecrire, mesurer }]: [Polices, Ecriture] = await Promise.all([charger('chargerPolices'), charger('ecriture')]);
		await chargerPolice('inter');
		const cadre = { largeur: 1080, hauteur: 1920 };
		const [image, { largeur, hauteur }] = [ecrire('I I', style, cadre), mesurer('I I', style, cadre)];
		const [l, h] = [largeur * 1080, hauteur * 1920];
		// En points depuis le coin haut gauche du fond ; négatif, depuis le coin bas droite.
		return Object.fromEntries(Object.entries(demandes).map(([nom, [x, y]]) => [nom, [...image.getContext('2d')!.getImageData(Math.round((image.width - l) / 2 + (x < 0 ? l + x : x)), Math.round((image.height - h) / 2 + (y < 0 ? h + y : y)), 1, 1).data]]));
	}, { style: { ...style, taille: 100, ...change }, demandes });
	const fond = await points({ fond: { couleur: '#c2185b', opacite: 1 } }, { coin: [2, 2], bord: [2, 70], haut: [40, 2], oppose: [-3, -70], dehors: [-4, 70], hors: [70, -1] });
	expect(fond.coin[3]).toBe(0);
	for (const nom of ['bord', 'haut', 'oppose', 'dehors', 'hors']) expect(fond[nom], nom).toEqual([194, 24, 91, 255]);
	expect(Math.abs((await points({ fond: { couleur: '#000000', opacite: 0.5 } }, { bord: [3, 70] })).bord[3] - 128)).toBeLessThanOrEqual(1);
	// Le jambage du premier I, puis juste à sa gauche : du contour, et plus rien au-delà.
	const jambage = { dedans: [14, 60], contour: [2, 60], loin: [-1, 5] } satisfies Record<string, [number, number]>;
	expect((await points({}, jambage)).contour[3]).toBe(0);
	const trait = await points({ contour: { couleur: '#00ff00', epaisseur: 0.1 } }, jambage);
	expect([trait.dedans, trait.contour]).toEqual([[255, 255, 255, 255], [0, 255, 0, 255]]);
});

test('mot par mot : les mots dits sont déjà à leur place, les suivants manquent', async ({ page }) => {
	const phrase = 'Semer puis arroser chaque matin les radis';
	const [toute, trois, aucun, plus] = [await lire(page, phrase), await lire(page, phrase, {}, debout, 3), await lire(page, phrase, {}, debout, 0), await lire(page, phrase, {}, debout, 99)];
	expect(trois.image).toEqual(toute.image);
	expect([trois.lignes[0].g, trois.lignes[0].h]).toEqual([toute.lignes[0].g, toute.lignes[0].h]);
	expect(trois.lignes).toHaveLength(1);
	expect(trois.lignes[0].d).toBeLessThan(toute.lignes[0].d - 100);
	expect(aucun.encre).toBeNull();
	expect(plus.encre).toEqual(toute.encre);
});

test('cinq cents caractères, un emoji, du chinois, du russe, un mot sans fin, des lettres géantes', async ({ page }) => {
	const long = 'Arroser le matin garde la terre fraîche. '.repeat(13).slice(0, 500);
	for (const [texte, change] of [
		[long, {}], ['Récolte 🥕👨‍👩‍👧‍👦', {}], ['第二十五天，收成開始了。', { police: 'noto-sans-tc' }], ['第二十五天', {}], ['Собирай редис через двадцать пять дней', {}],
		['a'.repeat(500), {}], ['Ça', { police: 'caveat', taille: 400, contour: { couleur: '#000000', epaisseur: 0.3 } }], [long, { taille: 400 }],
	] as [string, Partial<StyleTexte>][]) {
		const lue = await lire(page, texte, change);
		entier(lue);
		expect(lue.mesure.largeur, texte).toBeLessThanOrEqual(0.8);
		expect(Math.max(...lue.image)).toBeLessThanOrEqual(4096);
	}
	// Réduite, l'image garde la place qu'elle doit occuper.
	const geante = await lire(page, long, { taille: 400 });
	expect(geante.place.hauteur).toBeGreaterThan(20_000);
	expect(Math.abs(geante.image[0] / geante.image[1] / (geante.place.largeur / geante.place.hauteur) - 1)).toBeLessThan(0.01);
});

test('une police qui manque s’écrit en Inter, et se nomme ; elle se redemande', async ({ page }) => {
	const lues = await page.evaluate(async (style) => {
		const charger = (nom: string) => import(`/montage/${nom}.ts`);
		const [{ chargerPolice, chargerPolicesDe, policesManquantes }, { mesurer }, { MONTAGE_NEUTRE }]: [Polices, Ecriture, typeof import('../ecrans/montage/neutre.ts')] = await Promise.all([charger('chargerPolices'), charger('ecriture'), charger('neutre')]);
		const texte = (police: string, texte = 'Récolte') => ({ id: police, debut_s: 0, duree_s: 1, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune' as const, depart: 'aucune' as const, contenu: { sorte: 'texte' as const, texte, style: { ...style, police } } });
		const montage = { ...MONTAGE_NEUTRE, video: 'v', dessus: [texte('perso-jardin'), texte('oswald', '收成')] };
		const large = (police: string) => mesurer('Récolte', { ...style, police }, { largeur: 1080, hauteur: 1920 }).largeur;
		const avant = policesManquantes(montage);
		await chargerPolicesDe(montage);
		const [apres, inter, perdue, oswald] = [policesManquantes(montage), large('inter'), large('perso-jardin'), large('oswald')];
		await chargerPolice('perso-jardin', '/polices/caveat.woff2');
		return { avant, apres, inter, perdue, oswald, ensuite: policesManquantes(montage), retrouvee: large('perso-jardin') };
	}, style);
	expect(lues.avant.sort()).toEqual(['inter', 'noto-sans-tc', 'oswald', 'perso-jardin']);
	expect(lues.apres).toEqual(['perso-jardin']);
	expect(lues.perdue).toBe(lues.inter);
	expect(lues.oswald).toBeLessThan(lues.inter);
	expect(lues.ensuite).toEqual([]);
	expect(lues.retrouvee).toBeLessThan(lues.inter);
});
