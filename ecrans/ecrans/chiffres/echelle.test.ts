import assert from 'node:assert/strict';
import { test } from 'node:test';
import { echelleDe } from './echelle.ts';

const compte = { entier: true, permisParDix: true };

test('des graduations rondes depuis zéro, entières pour ce qui se compte', () => {
	assert.deepEqual(echelleDe([3, 9], compte).graduations, [0, 5, 10]);
	assert.deepEqual(echelleDe([1], compte).graduations, [0, 1]);
	assert.deepEqual(echelleDe([37.6, 80], { entier: false, permisParDix: false }).graduations, [0, 20, 40, 60, 80]);
	assert.deepEqual(echelleDe([], compte).graduations, [0, 1]);
});

test('un écart énorme passe par dix, là seulement où c’est permis', () => {
	assert.deepEqual(echelleDe([100, 120, 50000], compte).graduations, [100, 1000, 10000, 100000]);
	assert.equal(echelleDe([1, 2, 90], { entier: false, permisParDix: false }).parDix, false);
});

test('un zéro n’a pas de place sur une échelle par dix : elle reste droite', () => {
	const { parDix, graduations } = echelleDe([0, 100, 50000], compte);
	assert.deepEqual([parDix, graduations[0]], [false, 0]);
});
