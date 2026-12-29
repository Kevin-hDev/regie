import assert from 'node:assert/strict';
import { test } from 'node:test';
import { graduations, graduationsEntre } from './graduations.ts';

test('des pas ronds, et jamais tout au bout', () => {
	assert.deepEqual(graduations(12, 10), [0, 2, 4, 6, 8, 10]);
	assert.deepEqual(graduations(0, 10), []);
});

test('une durée absurde ne remplit pas la page', () => {
	for (const dureeS of [1e6, 1e11, Number.MAX_VALUE, Infinity, NaN]) assert.ok(graduations(dureeS, 10).length <= 11, `${dureeS}`);
});

test('entre deux instants, des pas ronds', () => {
	assert.deepEqual(graduationsEntre(3, 21, 4, 30).map(({ s }) => s), [0, 5, 10, 15, 20]);
	assert.deepEqual(graduationsEntre(0, 3, 0.9, 30), [0, 1, 2, 3].map((s) => ({ s, image: 0 })));
});

test('sous la seconde, 10, 5, 2 puis 1 image, et chaque seconde garde sa place', () => {
	const de = (ecartS: number, ips = 30) => graduationsEntre(0, 1, ecartS, ips).map(({ s, image }) => s * ips + image);
	assert.deepEqual(de(0.3), [0, 10, 20, 30]);
	assert.deepEqual(de(0.15), [0, 5, 10, 15, 20, 25, 30]);
	assert.equal(de(0.06).length, 16);
	assert.equal(de(0.03).length, 31);
	// À 24 images par seconde, 20 serait collée à la seconde suivante.
	assert.deepEqual(de(0.3, 24), [0, 10, 24]);
});

test('un fichier absurde ne remplit pas la page', () => {
	for (const aS of [1e12, Infinity]) assert.ok(graduationsEntre(0, aS, 0.001, 30).length <= 400);
	assert.deepEqual(graduationsEntre(5, 2, 1, 30), []);
});
