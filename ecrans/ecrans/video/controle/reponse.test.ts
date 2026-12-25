import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Controle } from '../../../plateforme/contrat/Controle.ts';
import type { PointControle } from '../../../plateforme/contrat/PointControle.ts';
import { reponseDe, reponseReseau } from './reponse.ts';

const point = (etat: PointControle['etat']): PointControle => ({ sujet: { type: 'format' }, etat, constats: [], decision: null, lecons: [] });
const controle = (autre: Partial<Controle> = {}): Controle => ({ compte: 'c', reseaux: [{ reseau: 'tiktok', restent: 0 }], restent: 0, points: [point('bon'), point('ecarte')], analyse: 'faite', figes: [], ...autre });

test('prête seulement quand tout est vérifié, ou qu’il n’y a rien à mesurer', () => {
	assert.equal(reponseDe(controle()).texte, 'Prête');
	assert.equal(reponseDe(controle({ analyse: 'sans_objet' })).texte, 'Prête');
});

const CAS: [string, Partial<Controle>, string][] = [
	['analyse en cours', { analyse: 'en_cours' }, 'Vérification en cours…'],
	['analyse en cours et des points ouverts', { analyse: 'en_cours', restent: 3 }, 'Vérification en cours…'],
	['analyse à faire', { analyse: 'a_faire' }, 'Pas encore vérifiée'],
	['analyse ratée', { analyse: 'ratee' }, 'Pas encore vérifiée'],
	['il en reste', { restent: 2 }, 'Il manque 2 choses'],
	['un point pas vérifié que le compte oublie', { points: [point('pas_verifie')] }, 'Il manque 1 chose'],
	['aucun compte', { compte: null }, 'Il manque 1 chose'],
];
for (const [nom, autre, attendu] of CAS) {
	test(`jamais prête : ${nom}`, () => {
		assert.equal(reponseDe(controle(autre)).texte, attendu);
	});
}

test('un réseau n’est prêt que si l’image et le son sont vérifiés et qu’il ne lui manque rien', () => {
	const de = (autre: Partial<Controle>, restent = 0) => reponseReseau(controle(autre), { reseau: 'tiktok', restent }).genre;
	assert.equal(de({}), 'prete');
	assert.equal(de({}, 1), 'manque');
	for (const analyse of ['a_faire', 'ratee'] as const) assert.equal(de({ analyse }), 'pas_verifiee');
	assert.equal(de({ analyse: 'en_cours' }), 'en_cours');
	assert.equal(de({ compte: null }), 'manque');
	assert.equal(de({ points: [point('pas_verifie')] }), 'manque');
	assert.equal(de({ restent: 2 }), 'manque');
});

test('ce qui ne manque qu’à un autre réseau n’empêche pas celui-ci d’être prêt', () => {
	const trop = (...reseaux: ('tiktok' | 'x')[]): PointControle => ({ ...point('a_regler'), constats: reseaux.map((reseau) => ({ type: 'trop_longue', reseau, duree_s: 240, max_s: 140 })) });
	const de = (un: PointControle) => reponseReseau(controle({ restent: 1, points: [un] }), { reseau: 'tiktok', restent: 0 }).genre;
	assert.equal(de(trop('x')), 'prete');
	assert.equal(de(trop('x', 'tiktok')), 'manque');
});
