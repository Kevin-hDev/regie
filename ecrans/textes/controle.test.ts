import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Constat } from '../plateforme/contrat/Constat.ts';
import { direConstat, imageArretee } from './controle.ts';

const net = (texte: string) => texte.replace(/[\u00a0\u202f]/g, ' ');
const dire = (constat: Constat) => net(direConstat(constat, (nom) => nom, () => ''));

test('une durée qui dépasse de peu ne se lit pas égale à la limite', () => {
	assert.equal(dire({ type: 'trop_longue', reseau: 'youtube', duree_s: 180.4, max_s: 180 }), 'youtube : dure 3 min 00,4 s, attendu 3 min 00 au plus');
	assert.equal(dire({ type: 'trop_longue', reseau: 'youtube', duree_s: 200.4, max_s: 180 }), 'youtube : dure 3 min 20, attendu 3 min 00 au plus');
	assert.equal(dire({ type: 'trop_courte', reseau: 'youtube', duree_s: 59.6, min_s: 60 }), 'youtube : dure 59,6 s, attendu 1 min 00 au moins');
	// Une limite réglée à la main garde sa virgule.
	assert.equal(dire({ type: 'trop_longue', reseau: 'x', duree_s: 91, max_s: 90.5 }), 'x : dure 1 min 31, attendu 1 min 30,5 s au plus');
	assert.equal(dire({ type: 'trop_longue', reseau: 'x', duree_s: 90.9, max_s: 90.5 }), 'x : dure 1 min 30,9 s, attendu 1 min 30,5 s au plus');
});

test('une image arrêtée dit son début et sa fin à la précision de sa durée', () => {
	assert.equal(net(imageArretee(6, 6.5)), 'Image arrêtée 0,5 s, de 0:06,0 à 0:06,5');
	assert.equal(net(imageArretee(6.5, 8)), 'Image arrêtée 1,5 s, de 0:06,5 à 0:08,0');
});
