import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { BilanMenage } from '../../plateforme/contrat/BilanMenage.ts';
import type { FichierTrouve } from '../../plateforme/contrat/FichierTrouve.ts';
import { bloquees, cleDeFichier, encoreLa } from './selection.ts';

const fichier = (chemin: string, utilise_par: string | null = null): FichierTrouve => ({ fichier: { type: 'source', source: 's', chemin }, nom: chemin, place: 'Rushs', genre: 'video', octets: 1, modifie_le: '2026-01-01T00:00:00Z', utilise_par });
const [a, b, c] = [fichier('a'), fichier('b'), fichier('c')];
const bilan = (...exemplaires: FichierTrouve[]): BilanMenage => ({ fait_le: '', doublons: [{ octets: 1, exemplaires }], oublies: [], incompletes: [], tronque: false });

test('la dernière copie ne se coche pas', () => {
	const coches = new Set([cleDeFichier(a), cleDeFichier(b)]);
	assert.deepEqual([...bloquees(bilan(a, b, c), coches)], [cleDeFichier(c)]);
	assert.equal(bloquees(bilan(a, b, c), new Set([cleDeFichier(a)])).size, 0);
});

test('un exemplaire protégé suffit à tout cocher ailleurs', () => {
	assert.equal(bloquees(bilan(a, fichier('p', 'Ma vidéo')), new Set([cleDeFichier(a)])).size, 0);
});

test('les fichiers partis perdent leur case', () => {
	assert.deepEqual(encoreLa(bilan(b), new Set([cleDeFichier(a), cleDeFichier(b)])), [b]);
});
