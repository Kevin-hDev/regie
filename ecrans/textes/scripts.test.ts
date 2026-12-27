import assert from 'node:assert/strict';
import { test } from 'node:test';
import { compter } from './scripts.ts';

test('un script se compte en mots, et en caractères pour le chinois', () => {
	assert.deepEqual(compter("L'eau d’hier, peut-être 3 fois."), { mots: 5, secondes: 2 });
	assert.deepEqual(compter('番茄，每天澆水。'), { mots: 6, secondes: 1.44 });
	assert.deepEqual(compter('打開 Régie 看看'), { mots: 5, secondes: 1.36 });
	assert.deepEqual(compter(''), { mots: 0, secondes: 0 });
});
