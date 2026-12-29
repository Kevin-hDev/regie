import assert from 'node:assert/strict';
import { test } from 'node:test';
import { colonnes, instantEcrit } from './planche.ts';

test('les colonnes rendent la planche la plus proche d\'un carré', () => {
	const pour = (l: number, h: number) => [2, 3, 4, 5, 9, 12].map((n) => colonnes(n, l, h));
	assert.deepEqual(pour(360, 640), [2, 3, 3, 4, 5, 5]);
	assert.deepEqual(pour(640, 360), [1, 2, 2, 2, 3, 3]);
});

test('l\'instant s\'écrit en minutes, secondes et dixième', () => {
	assert.deepEqual([0, 5, 59.96, 61.25, 7200].map(instantEcrit), ['0:00,0', '0:05,0', '1:00,0', '1:01,3', '120:00,0']);
});
