import assert from 'node:assert/strict';
import { test } from 'node:test';
import { seuilPour } from './seuil.ts';

test('le seuil ne dépasse pas la durée de l’exemple, sans sortir des bornes', () => {
	assert.equal(seuilPour(7.2 - 6), 1.2);
	assert.equal(seuilPour(1.25), 1.2);
	assert.equal(seuilPour(1.6), 1.5);
	assert.equal(seuilPour(9), 1.5);
	// La plus courte que Régie mesure : au seuil le plus bas, elle se signale encore.
	assert.equal(seuilPour(0.5), 0.5);
});
