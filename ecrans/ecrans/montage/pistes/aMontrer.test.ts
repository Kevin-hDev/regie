import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ELEMENTS_MAX, aMontrer } from './aMontrer.ts';

const suite = (combien: number, dureeS: number) => Array.from({ length: combien }, (_, rang) => ({ id: `p${rang}`, debutS: rang * dureeS, finS: (rang + 1) * dureeS }));

test('ceux qu’on voit, et eux seuls', () => {
	assert.deepEqual([...aMontrer(suite(100, 1), { deS: 10, aS: 12 }, 100, new Set())], ['p10', 'p11']);
});

test('trop étroits pour être visés, ils restent peints ; le choisi garde son bouton où qu’il soit', () => {
	assert.deepEqual([...aMontrer(suite(500, 1), { deS: 0, aS: 500 }, 2, new Set(['p499', null]))], ['p499']);
});

test('jamais plus que la borne : les plus larges d’abord', () => {
	const poses = [...suite(300, 1), { id: 'long', debutS: 0, finS: 90 }];
	const vus = aMontrer(poses, { deS: 0, aS: 300 }, 20, new Set());
	assert.equal(vus.size, ELEMENTS_MAX);
	assert.ok(vus.has('long'));
});
