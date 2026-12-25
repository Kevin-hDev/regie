import assert from 'node:assert/strict';
import { test } from 'node:test';
import { seuilSous } from './seuil.ts';

test('le seuil passe juste sous la durée de l’exemple, sans sortir des bornes', () => {
	assert.equal(seuilSous(7.2 - 6), 1.1);
	assert.equal(seuilSous(1.25), 1.2);
	assert.equal(seuilSous(1.6), 1.5);
	assert.equal(seuilSous(9), 1.5);
	assert.equal(seuilSous(0.5), 0.5);
});
