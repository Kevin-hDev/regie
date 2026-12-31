import assert from 'node:assert/strict';
import test from 'node:test';
import { demandeDe } from './touches.ts';

const RIEN = { code: '', metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };
const touche = (key: string, tenues: Partial<typeof RIEN> = {}) => ({ ...RIEN, key, ...tenues });

test('la commande est ⌘ sur Mac et Ctrl ailleurs, jamais l’autre', () => {
	for (const [surMac, tenue, autre] of [[true, { metaKey: true }, { ctrlKey: true }], [false, { ctrlKey: true }, { metaKey: true }]] as const) {
		assert.deepEqual(demandeDe(touche('b', tenue), surMac), { quoi: 'couper' });
		assert.deepEqual(demandeDe(touche('B', { ...tenue, shiftKey: true }), surMac), { quoi: 'couperPartout' });
		assert.deepEqual(demandeDe(touche('d', tenue), surMac), { quoi: 'dupliquer' });
		assert.deepEqual(demandeDe(touche('e', tenue), surMac), { quoi: 'exporter' });
		assert.deepEqual(['a', 'c', 'x', 'v'].map((lettre) => demandeDe(touche(lettre, tenue), surMac)), ['toutChoisir', 'copier', 'emporter', 'coller'].map((quoi) => ({ quoi })));
		for (const lettre of ['D', 'E', 'A', 'C', 'X', 'V']) assert.equal(demandeDe(touche(lettre, { ...tenue, shiftKey: true }), surMac), null);
		for (const lettre of ['b', 'e', 'a', 'c', 'x', 'v']) assert.equal(demandeDe(touche(lettre, autre), surMac), null);
		assert.deepEqual(['+', '-', '0'].map((key) => demandeDe(touche(key, tenue), surMac)), [1, -1, 0].map((sens) => ({ quoi: 'zoom', sens })));
	}
});

test('la lettre écrite compte, en majuscule verrouillée comme en azerty', () => {
	assert.deepEqual(demandeDe(touche('w', { code: 'KeyZ' })), { quoi: 'enleverApres' });
	assert.equal(demandeDe(touche('z', { code: 'KeyW' })), null);
	assert.deepEqual(demandeDe(touche('Q', { code: 'KeyA' })), { quoi: 'enleverAvant' });
	assert.deepEqual(demandeDe(touche('à', { code: 'Digit0', metaKey: true }), true), { quoi: 'zoom', sens: 0 });
});

test('les flèches avancent d’une image ou de cinq, et déplacent avec Alt', () => {
	assert.deepEqual(demandeDe(touche('ArrowLeft')), { quoi: 'image', images: -1 });
	assert.deepEqual(demandeDe(touche('ArrowRight', { shiftKey: true })), { quoi: 'image', images: 5 });
	assert.equal(demandeDe(touche('ArrowUp')), null);
	assert.deepEqual(demandeDe(touche('ArrowRight', { altKey: true })), { quoi: 'deplacer', images: 1, pistes: 0 });
	assert.deepEqual(demandeDe(touche('ArrowDown', { altKey: true })), { quoi: 'deplacer', images: 0, pistes: 1 });
});

test('une touche tenue avec une autre ne fait pas le geste de la première', () => {
	assert.deepEqual(demandeDe(touche('Z', { shiftKey: true })), { quoi: 'voirTout' });
	for (const seule of ['q', 'w', 'p', 'Delete']) for (const tenue of [{ metaKey: true }, { ctrlKey: true }, { altKey: true }, { shiftKey: true }]) assert.equal(demandeDe(touche(seule, tenue)), null, `${seule} ${JSON.stringify(tenue)}`);
	for (const lettre of ['b', 'e']) assert.equal(demandeDe(touche(lettre)), null);
});
