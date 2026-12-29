import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Animation } from '../plateforme/contrat/Animation.ts';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import { decouvrir, presence, vuA } from './animations.ts';

const TOUTES: Animation[] = ['aucune', 'fondu', 'zoom', 'glisser', 'lettres', 'mots', 'flou', 'monter', 'descendre', 'ouvrir', 'tourner'];
const dessus = (arrivee: Animation, depart: Animation = 'aucune', duree_s = 4): Dessus => ({ id: 't', debut_s: 1, duree_s, x: 0, y: 0, rotation: 0, opacite: 1, arrivee, depart, contenu: { sorte: 'media', media: 'm', largeur: 0.4, depart_s: 0 } });
const POSE = { opacite: 1, echelle: 1, baisse: 0, tourne: 0, flou: 0, decouverte: undefined };

test('une fois arrivé, tout est à sa place, sans rebond ni reste', () => {
	for (const arrivee of TOUTES) {
		// `tourne` peut valoir −0, qui est 0.
		const { tourne, ...reste } = presence(dessus(arrivee), 3);
		assert.deepEqual({ ...reste, tourne: Math.abs(tourne) }, POSE, arrivee);
		assert.deepEqual(vuA('Semer en mars', dessus(arrivee), 3), {}, arrivee);
	}
});

test('chacune va d’un trait vers sa place, sans jamais la dépasser', () => {
	const ecart = ({ opacite, echelle, baisse, tourne, flou, decouverte }: ReturnType<typeof presence>) => (1 - opacite) + (1 - echelle) + baisse + Math.abs(tourne) + flou + (1 - (decouverte?.part ?? 1));
	for (const arrivee of TOUTES) {
		const ecarts = Array.from({ length: 40 }, (_, rang) => ecart(presence(dessus(arrivee), 1 + rang / 40)));
		assert.ok(ecarts.every((un, rang) => un >= 0 && (rang === 0 || un <= ecarts[rang - 1])), arrivee);
	}
});

test('les lettres et les mots arrivent un à un, et s’en vont de même', () => {
	const vus = (t: number, sorte: 'lettres' | 'mots', depart: Animation = 'aucune') => vuA('Semer en mars', dessus(sorte, depart), t);
	assert.deepEqual(vus(1, 'lettres'), { lettres: 1 });
	assert.deepEqual(vus(1.1, 'lettres'), { lettres: 3 });
	const mot = vus(1.17, 'mots').vus!;
	assert.equal(mot, 1);
	assert.ok(vus(1.2, 'mots').vus! > 1 && vus(1.2, 'mots').vus! < 2);
	assert.deepEqual(vuA('Semer en mars', dessus('aucune', 'lettres'), 4.9), { lettres: 3 });
});

test('un long texte sur un temps court finit quand même de s’écrire avant la moitié', () => {
	const long = 'Arroser le pied des tomates chaque soir, jamais les feuilles. '.repeat(6).trim();
	for (const sorte of ['lettres', 'mots'] as const) assert.deepEqual(vuA(long, dessus(sorte, 'aucune', 2), 2.01), {}, sorte);
});

test('une image qui se découvre garde son bord en place', () => {
	const [entiere, coupe] = [[100, 0, 0, 40, 200, 300] as const, { x: 0, y: 0, l: 1, h: 1 }];
	const bas = decouvrir({ bord: 'bas', part: 0.5 }, entiere, coupe);
	assert.deepEqual([bas.matrice, bas.coupe], [[100, 0, 0, 20, 200, 310], { x: 0, y: 0, l: 1, h: 0.5 }]);
	const haut = decouvrir({ bord: 'haut', part: 0.5 }, entiere, coupe);
	assert.deepEqual([haut.matrice, haut.coupe], [[100, 0, 0, 20, 200, 290], { x: 0, y: 0.5, l: 1, h: 0.5 }]);
	const milieu = decouvrir({ bord: 'milieu', part: 0.5 }, entiere, coupe);
	assert.deepEqual([milieu.matrice, milieu.coupe], [[50, 0, 0, 40, 200, 300], { x: 0.25, y: 0, l: 0.5, h: 1 }]);
});
