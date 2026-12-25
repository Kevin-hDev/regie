import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ETIQUETTE_CARACTERES, ETIQUETTES_MAX } from '../../plateforme/contrat/bornes.ts';
import { lireEtiquettes } from './etiquettes.ts';

test('virgules, vides et doublons : la première écriture reste', () => {
	assert.deepEqual(lireEtiquettes(' Bois, bois ,, Cuisine '), ['Bois', 'Cuisine']);
	assert.deepEqual(lireEtiquettes(''), []);
});

test('chaque étiquette et la liste sont bornées', () => {
	assert.equal([...lireEtiquettes('é'.repeat(60))[0]].length, ETIQUETTE_CARACTERES);
	assert.equal(lireEtiquettes(Array.from({ length: 40 }, (_, rang) => `e${rang}`).join(',')).length, ETIQUETTES_MAX);
});
