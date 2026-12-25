import assert from 'node:assert/strict';
import { test } from 'node:test';
import { morceaux } from './evidence.ts';

/** Les mots trouvés entre crochets. */
const montrer = (texte: string, recherche: string) => morceaux(texte, recherche).map(({ texte: un, trouve }) => (trouve ? `[${un}]` : un)).join('');

test('les mots se retrouvent sans accents ni majuscules, et le texte ressort entier', () => {
	assert.equal(montrer('Un Été à la mer, un été ailleurs', 'ete'), 'Un [Été] à la mer, un [été] ailleurs');
	assert.equal(montrer('Le pain, puis le four', 'FOUR pain'), 'Le [pain], puis le [four]');
	assert.equal(montrer('Rien ici', 'lampe'), 'Rien ici');
});

test('la phrase entière passe avant ses mots', () => {
	assert.equal(montrer('à la mer, là-bas', 'a la  mer'), '[à la mer], là-bas');
});

test('lettres liées, accents décomposés, espaces insécables, émojis et HTML ne décalent rien', () => {
	assert.equal(montrer('Ma sœur, mon cœur', 'coeur'), 'Ma sœur, mon [cœur]');
	assert.equal(montrer('e\u0301te\u0301 fini', 'ete'), '[été] fini');
	assert.equal(montrer('Pourquoi\u00a0? Parce que', 'pourquoi ?'), '[Pourquoi\u00a0?] Parce que');
	assert.equal(montrer('🎬 <b>pain</b>', 'pain'), '🎬 <b>[pain]</b>');
});

test('une recherche vide ne montre rien', () => {
	assert.equal(montrer('Le pain', '  '), 'Le pain');
	assert.deepEqual(morceaux('', 'pain'), []);
});
