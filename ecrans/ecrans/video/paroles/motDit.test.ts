import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Phrase } from '../../../plateforme/contrat/Phrase.ts';
import { motA, phraseA, texteDe } from './motDit.ts';

const phrase = (id: string, ...mots: [debut_s: number, fin_s: number, texte: string][]): Phrase => ({ id, debut_s: mots[0][0], fin_s: mots.at(-1)![1], corrigee: false, mots: mots.map(([debut_s, fin_s, texte]) => ({ debut_s, fin_s, texte })) });
const PHRASES = [phrase('a', [1, 1.4, 'On'], [1.6, 2, 'pétrit.']), phrase('b', [5, 5.5, 'Puis'], [5.5, 6, 'on'], [6, 7, 'attend.'])];

test('le mot dit : celui qui a commencé, tenu entre deux mots, rien pendant un silence', () => {
	const dit = (instantS: number) => motA(PHRASES, instantS)?.texte ?? null;
	assert.deepEqual([0, 1, 1.5, 1.6, 1.99, 2, 4, 5, 5.7, 6.9, 7, 60].map(dit), [null, 'On', 'On', 'pétrit.', 'pétrit.', null, null, 'Puis', 'on', 'attend.', null, null]);
	assert.equal(motA([], 1), null);
});

test('la vidéo arrêtée une image avant le mot demandé marque ce mot, pas le précédent', () => {
	assert.equal(motA(PHRASES, 5.985)?.texte, 'attend.');
	assert.equal(phraseA(PHRASES, 4.985), 1);
});

test('la phrase garde sa place pendant un silence', () => {
	assert.deepEqual([0, 1, 4, 5, 60].map((instantS) => phraseA(PHRASES, instantS)), [-1, 0, 0, 1, 1]);
});

test('le texte d’une phrase est celui de ses mots', () => {
	assert.equal(texteDe(PHRASES[1]), 'Puis on attend.');
});
