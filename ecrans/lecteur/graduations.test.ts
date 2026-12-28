import assert from 'node:assert/strict';
import { test } from 'node:test';
import { graduations } from './graduations.ts';

test('des pas ronds, et jamais tout au bout', () => {
	assert.deepEqual(graduations(12, 10), [0, 2, 4, 6, 8, 10]);
	assert.deepEqual(graduations(0, 10), []);
});

test('une durée absurde ne remplit pas la page', () => {
	for (const dureeS of [1e6, 1e11, Number.MAX_VALUE, Infinity, NaN]) assert.ok(graduations(dureeS, 10).length <= 11, `${dureeS}`);
});
