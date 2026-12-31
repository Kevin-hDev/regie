import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import { cadrage } from './cadrage.ts';
import { couches, type CoucheImage } from './couches.ts';
import { vecteurs } from './vecteurs.ts';

const { avant } = vecteurs<{ avant: Montage }>('vecteurs-changer.json');
const cadre = { l: 1080, h: 1920 };
const plans = (montage: Montage, t: number) => couches(montage, t, cadre) as CoucheImage[];

test('à la place exacte d’une coupe, le plan de droite ; à la durée exacte, rien', () => {
	const [coupe, ...reste] = plans(avant, 4);
	assert.equal(reste.length, 0);
	assert.deepEqual([coupe.cle.split(' ')[1], coupe.media, coupe.opacite], ['plan-b', 'film', 1]);
	assert.ok(Math.abs(coupe.instantS - 10.001) < 1e-9);
	assert.deepEqual(couches(avant, 15, cadre), []);
});

test('un média jamais mesuré remplit le cadre au lieu de disparaître', () => {
	const medias = avant.medias.map((media) => ({ ...media, mesures: { ...media.mesures, largeur: null, hauteur: null } }));
	const [{ matrice }] = plans({ ...avant, medias }, 0);
	assert.deepEqual(matrice, cadrage(avant.plans[0].cadrage, cadre, cadre).matrice);
});
