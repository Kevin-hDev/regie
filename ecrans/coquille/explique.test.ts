import assert from 'node:assert/strict';
import { test } from 'node:test';
import { EXPLICATIONS } from '../textes/explications.ts';
import { explicationDe } from './explique.ts';
import { ACCUEIL, FAMILLES } from './rubriques.ts';

test('chaque page du menu a son explication, et aucune explication ne reste sans page', () => {
	const pages = [ACCUEIL, ...FAMILLES.flatMap(({ rubriques }) => rubriques)].map(({ chemin }) => chemin);
	assert.deepEqual(Object.keys(EXPLICATIONS).sort(), pages.sort());
});

test("une adresse tapée à la main n'attrape pas un nom de JavaScript", () => {
	for (const page of ['constructor', 'toString', '__proto__', 'reglages', 'video/a1']) assert.equal(explicationDe(page), undefined);
});
