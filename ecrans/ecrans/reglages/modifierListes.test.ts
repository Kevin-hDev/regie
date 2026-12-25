import assert from 'node:assert/strict';
import { test } from 'node:test';
import { basculerExigence, deplacer } from './modifierListes.ts';

const ETAPES = ['a', 'b', 'c'].map((id) => ({ id, nom: id, exigences: [] }));

test('déplacer réordonne et ignore un rang hors de la liste', () => {
	assert.deepEqual(deplacer(ETAPES, 2, 0).map(({ id }) => id), ['c', 'a', 'b']);
	assert.equal(deplacer(ETAPES, 0, -1), ETAPES);
	assert.equal(deplacer(ETAPES, 2, 3), ETAPES);
});

test('une exigence se coche et se décoche', () => {
	assert.deepEqual(basculerExigence(['video'], 'script'), ['video', 'script']);
	assert.deepEqual(basculerExigence(['video'], 'video'), []);
});
