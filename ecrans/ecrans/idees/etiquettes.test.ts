import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ETIQUETTE_CARACTERES, ETIQUETTES_MAX } from '../../plateforme/contrat/bornes.ts';
import { lireEtiquettes, tropDEtiquettes } from './etiquettes.ts';

test('virgules, vides et doublons : la première écriture reste', () => {
	assert.deepEqual(lireEtiquettes(' Bois, bois ,, Cuisine '), ['Bois', 'Cuisine']);
	assert.deepEqual(lireEtiquettes(''), []);
});

test('trop longue ou trop nombreuses : rien n’est coupé, et ça se sait', () => {
	const liste = (nombre: number) => lireEtiquettes(Array.from({ length: nombre }, (_, rang) => `e${rang}`).join(','));
	assert.equal(liste(ETIQUETTES_MAX + 1).length, ETIQUETTES_MAX + 1);
	assert.deepEqual([tropDEtiquettes(liste(ETIQUETTES_MAX)), tropDEtiquettes(liste(ETIQUETTES_MAX + 1))], [false, true]);
	// Par caractère, comme le moteur les compte : un dessin en vaut un.
	assert.deepEqual([tropDEtiquettes(['🍞'.repeat(ETIQUETTE_CARACTERES)]), tropDEtiquettes(['é'.repeat(ETIQUETTE_CARACTERES + 1)])], [false, true]);
});
