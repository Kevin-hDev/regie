import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LISTE, categorieDe, lienReglages } from './categories.ts';

test('chaque catégorie a son adresse, et une adresse inconnue mène à la première', () => {
	for (const une of LISTE) assert.equal(categorieDe(lienReglages(une).slice(2)), une);
	for (const chemin of ['reglages', 'reglages/', 'reglages/constructor', 'reglages/comptes/x']) assert.equal(categorieDe(chemin), 'general');
});
