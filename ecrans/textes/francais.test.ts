import assert from 'node:assert/strict';
import { test } from 'node:test';
import { contient, fr } from './francais.ts';

test('on trouve sans accents, sans majuscules et sans lettres liées', () => {
	assert.ok(contient('Trois nœuds à connaître', 'noeuds connaitre'));
	assert.ok(contient('Ex æquo', 'EX AEQUO'));
	assert.ok(contient('noeud', 'nœud'));
	assert.ok(!contient('Trois nœuds', 'quatre'));
});

test('un nombre ne quitte pas son unité', () => assert.equal(fr('340 Ko : lu'), '340\u00a0Ko\u00a0: lu'));
