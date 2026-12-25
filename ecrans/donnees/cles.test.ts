import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cleDe } from './cles.ts';

test('chaque vidéo a son historique, et une annonce les relit tous d’un coup', () => {
	const [a, b, tout] = ['a', 'b', null].map((video) => cleDe({ type: 'historique', video }));
	assert.notDeepEqual(a, b);
	assert.notDeepEqual(a, tout);
	for (const cle of [a, b, tout]) assert.equal(cle[0], 'historique');
});
