import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Phrase } from '../plateforme/contrat/Phrase.ts';
import { corrigerPhrase } from './corriger.ts';

const phrase: Phrase = { id: 'p', debut_s: 2, fin_s: 4, mots: [{ debut_s: 2.1, fin_s: 2.6, texte: 'Paillé' }, { debut_s: 2.9, fin_s: 3.8, texte: 'vos' }], corrigee: false };

test('autant de mots : chacun garde ses instants', () => {
	const rendue = corrigerPhrase(phrase, '  Paillez\nbien.  ');
	assert.deepEqual(rendue, { ...phrase, corrigee: true, mots: [{ debut_s: 2.1, fin_s: 2.6, texte: 'Paillez' }, { debut_s: 2.9, fin_s: 3.8, texte: 'bien.' }] });
	assert.equal(phrase.corrigee, false);
});

test('un mot de plus ou de moins : ils se partagent la phrase selon leur longueur', () => {
	assert.deepEqual(corrigerPhrase(phrase, 'Paillez le pied').mots, [
		{ debut_s: 2, fin_s: 3.077, texte: 'Paillez' }, { debut_s: 3.077, fin_s: 3.385, texte: 'le' }, { debut_s: 3.385, fin_s: 4, texte: 'pied' },
	]);
	assert.deepEqual(corrigerPhrase(phrase, 'Paillez').mots, [{ debut_s: 2, fin_s: 4, texte: 'Paillez' }]);
});

test('l’arrondi ne fait pas sortir un mot de sa phrase', () => {
	const { mots } = corrigerPhrase({ ...phrase, debut_s: 2.0006, fin_s: 3.9996 }, 'Pailler tout le pied');
	assert.ok(mots[0].debut_s >= 2.0006 && mots.at(-1)!.fin_s <= 3.9996);
});

test('un texte vidé ne laisse aucun mot', () => assert.deepEqual(corrigerPhrase(phrase, ' \n ').mots, []));
