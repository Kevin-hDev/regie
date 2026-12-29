import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setImmediate as souffler } from 'node:timers/promises';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import type { Couche } from './couches.ts';
import { images, type Ouvrir } from './images.ts';
import type { Image } from './peintre.ts';
import { vecteurs } from './vecteurs.ts';

const { avant } = vecteurs<{ avant: Montage }>('vecteurs-changer.json');
const film = avant.medias.find(({ id }) => id === 'film')!;
const modele = avant.plans[0];
/** Des plans d'une seconde, chacun sur son média : `a`, `b`… ; 30 images par seconde. */
const montageDe = (...noms: string[]): Montage => ({
	...avant, medias: [...new Set(noms)].map((id) => ({ ...film, id, genre: id === 'photo' ? 'image' as const : 'video' as const })),
	plans: noms.map((media, rang): Plan => ({ ...modele, id: `plan-${rang}`, media, debut_s: rang, duree_s: 1 })),
});

/** Un faux lecteur de médias, qui compte ce qui reste ouvert. `retenir` : les ouvertures attendent `laisser`. Fermé, le média `coupe` refuse ce qu'il lisait. */
function atelier(montage: Montage, retenir = false) {
	const [ouverts, vivantes, erreurs] = [new Set<string>(), new Set<object>(), [] as unknown[]];
	const [peintes, lues, ouvertures, decodees]: string[][] = [[], [], [], []];
	let [laisser, plusOuverts, plusVivantes] = [() => {}, 0, 0];
	const porte = new Promise<void>((suite) => { laisser = suite; if (!retenir) suite(); });
	const image = (media: string, instantS: number) => {
		const nom = `${media} ${Math.round(instantS * 30)}`;
		const rendue = { timestamp: 0, nom, close: () => { assert.ok(vivantes.delete(rendue), `${nom} fermée deux fois`); } };
		decodees.push(nom);
		vivantes.add(rendue);
		plusVivantes = Math.max(plusVivantes, vivantes.size);
		return rendue as unknown as VideoFrame;
	};
	const ouvrir: Ouvrir = {
		video: async (media) => {
			ouvertures.push(media);
			await porte;
			if (media === 'casse') throw new Error('illisible');
			ouverts.add(media);
			plusOuverts = Math.max(plusOuverts, ouverts.size);
			return {
				imageA: async (instantS) => { lues.push(media); await souffler(); if (media === 'coupe' && !ouverts.has(media)) throw new Error('fermé'); return image(media, instantS); },
				suite: async function* (instants) { for (const instantS of instants) { await souffler(); yield image(media, instantS); } },
				fermer: () => ouverts.delete(media),
			};
		},
		photo: async (media) => { await porte; ouverts.add(media); return { width: 4, close: () => { assert.ok(ouverts.delete(media)); } } as unknown as ImageBitmap; },
	};
	const peindre = (_: unknown, couches: { couche: Couche; image: Image }[]) => { peintes.push(couches.map(({ couche, image: une }) => `${couche.plan} ${(une as unknown as { nom?: string }).nom ?? 'photo'}`).join() || 'fond'); };
	const regarde = { montage, cadre: { l: 1080, h: 1920 }, adresse: (id: string) => (id === 'absent' ? null : id) };
	return { ...images(regarde, peindre, (cause) => erreurs.push(cause), ouvrir), regarde, laisser, ouverts, vivantes, peintes, erreurs, lues, ouvertures, decodees, maxima: () => ({ medias: plusOuverts, images: plusVivantes }) };
}
const attendre = async () => { for (let i = 0; i < 40; i++) await souffler(); };
const rienNeReste = ({ ouverts, vivantes }: ReturnType<typeof atelier>) => assert.deepEqual([ouverts.size, vivantes.size], [0, 0], 'tout est fermé');

test('dix sauts d’un coup : la dernière image demandée reste, et les autres sont fermées', async () => {
	const lieu = atelier(montageDe('a', 'b'));
	for (let n = 0; n < 10; n++) lieu.viser(n * 6);
	await attendre();
	assert.equal(lieu.peintes.at(-1), 'plan-1 b 54');
	assert.deepEqual(lieu.lues, ['a', 'b'], 'le premier saut, puis le dernier : ceux du milieu ne sont pas lus');
	assert.equal(lieu.vivantes.size, 1);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
	assert.deepEqual(lieu.erreurs, []);
});

test('fermer pendant une ouverture ou une lecture ne laisse rien ouvert, et ne se plaint pas', async () => {
	for (const geste of ['viser', 'suivre'] as const) for (const media of ['a', 'coupe']) for (const retenir of [true, false]) {
		const lieu = atelier(montageDe(media, 'b'), retenir);
		lieu[geste](3);
		// Assez pour que l'image soit demandée, pas assez pour qu'elle arrive.
		for (let i = 0; !retenir && i < 5; i++) await Promise.resolve();
		if (!retenir && geste === 'viser') assert.deepEqual(lieu.lues, [media]);
		lieu.fermer();
		lieu.laisser();
		await attendre();
		rienNeReste(lieu);
		assert.deepEqual([lieu.erreurs, lieu.peintes.length], [[], 0]);
	}
});

test('en lecture, chaque image passe une fois, la coupe est prête, et la mémoire reste bornée', async () => {
	const lieu = atelier(montageDe('a', 'b', 'photo', 'd', 'e'));
	lieu.viser(0);
	await attendre();
	// À la coupe, un seul passage : l'image doit déjà être là.
	for (let n = 0; n < 150; n++) { lieu.suivre(n); await attendre(); if (n === 0 || n % 30 !== 0) lieu.suivre(n); }
	const attendues = Array.from({ length: 150 }, (_, n) => { const rang = Math.floor(n / 30); return rang === 2 ? 'plan-2 photo' : `plan-${rang} ${'ab de'[rang]} ${n}`; });
	assert.deepEqual(lieu.peintes, ['plan-0 a 0', ...new Set(attendues)]);
	const { medias, images: plus } = lieu.maxima();
	assert.ok(medias <= 3, `${medias} médias ouverts`);
	assert.ok(plus <= 6, `${plus} images gardées`);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('en retard, la lecture saute les images dépassées', async () => {
	const lieu = atelier(montageDe('a'));
	lieu.suivre(0);
	await attendre();
	lieu.suivre(20);
	await attendre();
	lieu.suivre(20);
	assert.equal(lieu.peintes.at(-1), 'plan-0 a 20');
	assert.ok(lieu.decodees.length < 10, `${lieu.decodees.length} images décodées`);
	lieu.fermer();
});

test('changer un plan repeint sans relire son image ; en lecture, son flux continue', async () => {
	const montage = montageDe('a', 'b');
	const lieu = atelier(montage);
	lieu.viser(5);
	await attendre();
	const zoom = (de: number) => ({ ...lieu.regarde, montage: { ...montage, plans: montage.plans.map((plan) => ({ ...plan, cadrage: { ...plan.cadrage, zoom: de } })) } });
	lieu.changer(zoom(2));
	lieu.viser(5);
	await attendre();
	assert.deepEqual([lieu.peintes, lieu.lues], [['plan-0 a 5', 'plan-0 a 5'], ['a']]);
	lieu.suivre(5);
	await attendre();
	lieu.suivre(6);
	await attendre();
	lieu.changer(zoom(3));
	lieu.suivre(7);
	await attendre();
	lieu.suivre(8);
	assert.deepEqual(lieu.peintes.slice(-3), ['plan-0 a 6', 'plan-0 a 7', 'plan-0 a 8']);
	// Coupé en deux, tout change de place : ce qui ne sert plus se ferme.
	lieu.changer({ ...lieu.regarde, montage: montageDe('c') });
	lieu.suivre(8);
	await attendre();
	lieu.suivre(8);
	assert.equal(lieu.peintes.at(-1), 'plan-0 c 8');
	// Une autre cadence au même endroit : le rang 9 n'est plus le même instant.
	lieu.changer({ ...lieu.regarde, montage: { ...montageDe('c'), format: { ...montage.format, images_par_s: 60 } } });
	lieu.suivre(20);
	await attendre();
	lieu.suivre(20);
	assert.equal(lieu.peintes.at(-1), 'plan-0 c 10');
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('un saut encore en route ne se peint pas sur la lecture, et changer le plan suivant ne ferme pas celui qu’on lit', async () => {
	const lieu = atelier(montageDe('a', 'b'));
	lieu.viser(3);
	for (let i = 0; i < 5; i++) await Promise.resolve();
	lieu.suivre(10);
	await attendre();
	assert.deepEqual([lieu.lues, lieu.peintes, lieu.vivantes.size > 0], [['a'], [], true]);
	for (const suivant of ['c', 'd', 'e', 'f']) {
		lieu.changer({ ...lieu.regarde, montage: montageDe('a', suivant) });
		lieu.suivre(11);
		await attendre();
		assert.ok(lieu.ouverts.has('a') && lieu.ouverts.has(suivant) && lieu.ouverts.size <= 3);
	}
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('la même photo sur deux plans se repeint au changement de plan : chacun a son cadrage', async () => {
	const lieu = atelier(montageDe('photo', 'photo'));
	lieu.viser(0);
	await attendre();
	lieu.viser(35);
	await attendre();
	assert.deepEqual(lieu.peintes, ['plan-0 photo', 'plan-1 photo']);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('un média illisible se dit, une fois par essai ; sans adresse, il reste le fond', async () => {
	const lieu = atelier(montageDe('casse', 'absent'));
	lieu.viser(0);
	await attendre();
	lieu.suivre(0);
	await attendre();
	lieu.suivre(1);
	assert.deepEqual([lieu.erreurs.length, lieu.ouvertures], [2, ['casse', 'casse']]);
	lieu.viser(35);
	assert.deepEqual(lieu.peintes, ['fond']);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});
