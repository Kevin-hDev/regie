// Le son d'un montage, rendu sans haut-parleur et comparé trame par trame à celui des fichiers.
import type { Page } from '@playwright/test';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import type { Partie } from '../ecrans/plateforme/contrat/Partie.ts';
import { FILM, son } from './montage/film.ts';
import { servir } from './montageFichiers.ts';
import { expect, test } from './page.ts';

type Son = typeof import('../ecrans/montage/son.ts');
/** Un bout de fichier tel qu'on doit l'entendre : de `de` à `a` dans le montage, à partir de `depuis` dans le fichier, `pas` fois plus vite. */
type Attendu = { nom: string; de: number; a: number; depuis: number; pas?: number; gain?: number };
type Demande = { vu: MontageVu; depuis?: number; rythme?: number; muet?: boolean; secondes: number; attendus: Attendu[]; /** Ce qui arrive en route, à `a` secondes. */ gestes?: { a: number; vu?: MontageVu; muet?: boolean; fin?: true }[]; /** Les bords, où le son monte ou descend, ne se comparent pas. */ sauf?: [number, number][] };

/** Rend le plus grand écart entre ce qui sort et ce qui est attendu, là où ça se compare, et où il est. */
const ecouter = (page: Page, demande: Demande) => page.evaluate(async ({ vu, depuis = 0, rythme = 1, muet = false, secondes, attendus, gestes = [], sauf = [] }) => {
	const { jouerMontage } = await import(`/montage/${'son'}.ts`) as Son;
	const [hertz, attente] = [48_000, 0.1];
	const contexte = new OfflineAudioContext(2, Math.ceil((secondes + attente) * hertz), hertz);
	const erreurs: string[] = [];
	const joue = jouerMontage(contexte, vu, { depuis, rythme, muet, adresse: (media) => `/essai/${media}`, echec: (cause) => erreurs.push(String(cause)) });
	const pause = () => new Promise((suite) => setTimeout(suite, 350));
	await pause();
	const instants: number[] = [];
	for (let s = 1; s < secondes; s++) void contexte.suspend(s).then(async () => {
		instants.push(joue.instant() - depuis - (contexte.currentTime - attente) * rythme);
		for (const geste of gestes.filter(({ a }) => a === s)) {
			if (geste.vu) joue.regler(geste.vu);
			if (geste.muet !== undefined) joue.muter(geste.muet);
			if (geste.fin) joue.arreter();
		}
		await pause();
		void contexte.resume();
	});
	const rendu = await contexte.startRendering();
	const fichiers = new Map(await Promise.all([...new Set(attendus.map(({ nom }) => nom))].map(async (nom) => [nom, new Int16Array(await (await fetch(`/essai/${nom}`)).arrayBuffer(), 44)] as const)));
	const [ecarts, maxima] = [[0, 0], [0, 0]];
	for (const voie of [0, 1]) for (let trame = 0; trame < secondes * hertz; trame++) {
		const t = depuis + (trame / hertz) * rythme;
		if (sauf.some(([de, a]) => t >= de && t <= a)) continue;
		let [voulu, retombe] = [0, false];
		for (const { nom, de, a, depuis: debut, pas = 1, gain = 1 } of attendus) {
			if (t < de || t >= a) continue;
			const [place, octets] = [(debut + (t - de) * pas) * hertz, fichiers.get(nom)!];
			const avant = Math.floor(place + 1e-6);
			const part = Math.max(0, place - avant);
			const [precedent, ici, apres] = [-2, 0, 2].map((saut) => octets[avant * 2 + saut + voie] ?? 0);
			// Le navigateur arrondit la vitesse : deux millièmes de trame au bout d'une seconde, qui ne se voient que là où la rampe retombe.
			retombe ||= pas !== 1 && Math.max(Math.abs(apres - ici), Math.abs(ici - precedent)) > 1000;
			voulu += (gain * (ici * (1 - part) + apres * part)) / 32_768;
		}
		if (retombe) continue;
		const lu = rendu.getChannelData(voie)[trame + attente * hertz];
		maxima[voie] = Math.max(maxima[voie], Math.abs(lu));
		if (Math.abs(lu - voulu) > ecarts[0]) [ecarts[0], ecarts[1]] = [Math.abs(lu - voulu), t];
	}
	joue.arreter();
	return { ecart: ecarts[0], a: ecarts[1], maxima, erreurs, horloge: Math.max(0, ...instants.map(Math.abs)) < 1e-9 };
}, demande);

const SANS_BAISSE: MontageVu = { ...FILM, voix: [] };
const LONGUE: Attendu = { nom: 'longue.wav', de: 0, a: 2, depuis: 2 };
const PLANS: Attendu[] = [LONGUE, { nom: 'autre.wav', de: 2, a: 3.5, depuis: 0 }, { nom: 'longue.wav', de: 3.5, a: 5.5, depuis: 5 }];
const VOIX: Attendu = { nom: 'voix.wav', de: 1, a: 3, depuis: 0 };
const AIR: Attendu = { nom: 'musique.wav', de: 0.5, a: 5, depuis: 0 };
/** Le même son, dont le gain change en route. */
const morceaux = (un: Attendu, ...gains: [a: number, gain: number][]) => gains.map(([a, gain], rang) => { const de = gains[rang - 1]?.[0] ?? un.de; return { ...un, de, a, depuis: un.depuis + de - un.de, gain }; });
const autour = (...instants: number[]) => instants.map((t): [number, number] => [t - 0.001, t + 0.012]);
const BORDS = autour(0, 0.5, 1, 2, 3, 3.5, 5, 5.5);
/** Un seul son, sur dix secondes sans aucun plan. */
const seul = (partie: Partie, sons = FILM.sons): MontageVu => ({ ...FILM, sons, voix: [], montage: { ...FILM.montage, plans: [], pistes: [{ id: 'p', sorte: 'musique', coupee: false, parties: [partie] }] } });
/** Un cran entre deux trames voisines des fichiers fait 0,00003 : un son décalé d'une seule trame se voit. */
const JUSTE = 1e-6;

test.beforeEach(async ({ page }) => {
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await page.goto('/vide.html');
});

test('chaque trame est à sa place, sans couture d’une seconde à l’autre, d’où qu’on parte', async ({ page }) => {
	await servir(page);
	for (const depuis of [0, 2.5]) {
		const lu = await ecouter(page, { vu: SANS_BAISSE, depuis, secondes: 6 - depuis, attendus: [...PLANS, VOIX, AIR], sauf: [...BORDS, ...autour(depuis)] });
		expect(lu.ecart, `à ${lu.a} s`).toBeLessThan(JUSTE);
		expect(lu).toMatchObject({ erreurs: [], horloge: true });
	}
});

test('la musique baisse sous la voix, et remonte', async ({ page }) => {
	await servir(page);
	const passages: [number, number][] = [...BORDS, [1, 1.32], [3.48, 4.32]];
	const lu = await ecouter(page, { vu: FILM, secondes: 6, attendus: [...PLANS, VOIX, ...morceaux(AIR, [1, 1], [3.9, 10 ** (-10 / 20)], [5, 1])], sauf: passages });
	expect(lu.ecart, `à ${lu.a} s`).toBeLessThan(JUSTE);
});

test('changer le montage en route : l’horloge ne bouge pas, et rien ne claque', async ({ page }) => {
	await servir(page);
	const [voix, musique] = FILM.montage.pistes;
	const apres: MontageVu = { ...SANS_BAISSE, montage: { ...FILM.montage, pistes: [{ ...voix, coupee: true }, { ...musique, parties: [{ ...musique.parties[0], volume: -6 }] }] } };
	const lu = await ecouter(page, {
		vu: SANS_BAISSE, secondes: 6, gestes: [{ a: 1, vu: SANS_BAISSE }, { a: 2, vu: apres }],
		attendus: [...PLANS, { ...VOIX, a: 1.92 }, ...morceaux(AIR, [1.92, 1], [5, 10 ** (-6 / 20)])],
		// Le premier changement ne change rien : il ne doit pas s'entendre. Le second arrive à 1,9 s, et prend 30 ms.
		sauf: [...BORDS, [1.9, 1.94]],
	});
	expect(lu.ecart, `à ${lu.a} s`).toBeLessThan(JUSTE);
	expect(lu).toMatchObject({ erreurs: [], horloge: true });
});

test('couper le son, le rendre, arrêter', async ({ page }) => {
	await servir(page);
	// Le contexte a 0,1 s d'avance sur le montage. Le volume descend en se rapprochant de zéro : 70 ms pour ne plus rien mesurer.
	const entendus = [...PLANS, VOIX, AIR].flatMap((un) => [[0, 1.9], [2.9, 3.9]].map(([de, a]) => ({ ...un, de: Math.max(un.de, de), a: Math.min(un.a, a), depuis: un.depuis + Math.max(0, de - un.de) })));
	const lu = await ecouter(page, {
		vu: SANS_BAISSE, secondes: 6, gestes: [{ a: 2, muet: true }, { a: 3, muet: false }, { a: 4, fin: true }],
		attendus: entendus, sauf: [...BORDS, [1.9, 1.97], [2.9, 2.97], [3.9, 3.92]],
	});
	expect(lu.ecart, `à ${lu.a} s`).toBeLessThan(JUSTE);
	expect(lu).toMatchObject({ erreurs: [], horloge: true });
});

test('un son lu en retard se coupe au lieu de glisser', async ({ page }) => {
	let laisser = () => {};
	const porte = new Promise<void>((suite) => { laisser = suite; });
	// La deuxième seconde de la musique n'arrive qu'après avoir été dépassée.
	let retenues = 0;
	await servir(page, { retenir: async (nom, de) => { if (nom === 'musique.wav' && de === 44 + 48_000 * 4) { retenues += 1; await porte; } } });
	const vu = seul(son('air', 'musique', 0, 6));
	setTimeout(laisser, 1200);
	const lu = await ecouter(page, { vu, secondes: 6, attendus: [{ ...AIR, de: 0, a: 1 }, { ...AIR, de: 4, a: 6, depuis: 4 }], sauf: [...autour(0, 1, 6), [1, 4]] });
	expect(retenues).toBe(1);
	expect(lu.ecart, `à ${lu.a} s`).toBeLessThan(JUSTE);
	expect(lu.erreurs).toEqual([]);
});

test('deux changements coup sur coup : le premier, lu en retard, ne reprend pas la place du second', async ({ page }) => {
	let laisser = () => {};
	const porte = new Promise<void>((suite) => { laisser = suite; });
	let ouvertures = 0;
	await servir(page, { retenir: async (nom, de) => {
		if (nom === 'voix.wav') await porte;
		// La musique rouverte : c'est le second changement qui se lit.
		if (nom === 'musique.wav' && de === 0) { ouvertures += 1; if (ouvertures === 2) setTimeout(laisser, 400); }
	} });
	const lu = await ecouter(page, {
		vu: seul(son('air', 'musique', 0, 6)), secondes: 6, gestes: [{ a: 1, vu: seul(son('mots', 'voix', 0, 6)) }, { a: 2, vu: seul(son('air', 'musique', 0, 6, { volume: -6 })) }],
		attendus: morceaux({ ...AIR, de: 0 }, [1.92, 1], [6, 10 ** (-6 / 20)]), sauf: [...autour(0, 6), [1.9, 1.94]],
	});
	expect(lu.ecart, `à ${lu.a} s`).toBeLessThan(JUSTE);
	expect(lu.erreurs).toEqual([]);
});

test('le son se lit avec quatre secondes d’avance, pas tout entier ; arrêté avant d’être lu, il ne se lit pas', async ({ page }) => {
	let laisser = () => {};
	let porte = Promise.resolve();
	const { demandes } = await servir(page, { retenir: () => porte });
	const vu = seul(son('air', 'musique', 0, 19));
	await ecouter(page, { vu, secondes: 1, attendus: [] });
	// L'en-tête, puis une demande par seconde.
	expect(demandes.length).toBeGreaterThan(4);
	expect(demandes.length).toBeLessThanOrEqual(8);

	demandes.length = 0;
	porte = new Promise((suite) => { laisser = suite; });
	await ecouter(page, { vu, secondes: 2, gestes: [{ a: 1, fin: true }], attendus: [] });
	laisser();
	await page.waitForTimeout(300);
	expect(demandes).toEqual(['musique.wav']);
});

test('à chaque vitesse, de lecture ou du son, la place reste juste', async ({ page }) => {
	await servir(page);
	// Pas sur une seconde ronde : chaque morceau d'une seconde commence alors entre deux trames du fichier.
	const debut = 48_002 / 48_000;
	const vite = son('air', 'musique', debut, 4, { depart_s: 2.4, vitesse: 1.2 });
	const etire = [...FILM.sons, { ...FILM.sons[2], media: 'musique', vitesse: 1.2, garder_hauteur: true }];
	// La montée du début se règle toutes les 5 ms : elle déborde un peu.
	const BOUTS: [number, number][] = [[0.999, 1.016], ...autour(5)];
	const cas: [string, Demande][] = [
		['lue deux fois plus vite', { vu: SANS_BAISSE, rythme: 2, secondes: 3, attendus: [...PLANS, VOIX, AIR], sauf: BORDS.map(([de, a]) => [de, a + 0.012]) }],
		['lue deux fois moins vite', { vu: SANS_BAISSE, rythme: 0.5, secondes: 5, attendus: [...PLANS, VOIX, AIR], sauf: BORDS }],
		['son pas encore étiré', { vu: seul(vite), secondes: 6, attendus: [{ nom: 'musique.wav', de: debut, a: 5, depuis: 2.4, pas: 1.2 }], sauf: BOUTS }],
		// Le son étiré est ici un autre fichier, pour savoir lequel on entend.
		['son étiré', { vu: seul(vite, etire), secondes: 6, attendus: [{ nom: 'voix.wav', de: debut, a: 5, depuis: 2 }], sauf: BOUTS }],
		['étiré, l’autre hauteur demandée', { vu: seul({ ...vite, garder_hauteur: false }, etire), secondes: 3, attendus: [{ nom: 'musique.wav', de: debut, a: 5, depuis: 2.4, pas: 1.2 }], sauf: BOUTS }],
	];
	for (const [nom, demande] of cas) {
		const lu = await ecouter(page, demande);
		expect(lu.ecart, `${nom}, à ${lu.a} s`).toBeLessThan(JUSTE);
		expect(lu, nom).toMatchObject({ erreurs: [], horloge: true });
	}
});

test('muet, rien ne sort ; un son pas encore prêt se tait ; un son illisible se dit', async ({ page }) => {
	await servir(page);
	expect(await ecouter(page, { vu: FILM, muet: true, secondes: 1, attendus: [] })).toMatchObject({ maxima: [0, 0], erreurs: [] });
	expect(await ecouter(page, { vu: { ...FILM, sons: [] }, secondes: 1, attendus: [] })).toMatchObject({ maxima: [0, 0], erreurs: [], horloge: true });
	const casse = FILM.sons.map((un) => (un.media === 'musique' ? { ...un, adresse: 'absent.wav' } : un));
	expect((await ecouter(page, { vu: { ...FILM, sons: casse }, secondes: 1, attendus: [] })).erreurs).toEqual(['Error: Média illisible (404)']);
});
