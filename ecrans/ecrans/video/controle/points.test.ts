import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { PointControle } from '../../../plateforme/contrat/PointControle.ts';
import type { Sujet } from '../../../plateforme/contrat/Sujet.ts';
import { cleSujet, nomSujet, parUrgence, remedes } from './points.ts';

const point = (sujet: Sujet, etat: PointControle['etat']): PointControle => ({ sujet, etat, constats: [], decision: null, pour: null, lecons: [] });

test('ce qui reste passe devant, et l’ordre du moteur tient à état égal', () => {
	const points = [point({ type: 'fichier' }, 'bon'), point({ type: 'zones' }, 'pas_verifie'), point({ type: 'legende' }, 'ecarte'), point({ type: 'volume' }, 'a_regler'), point({ type: 'musique' }, 'a_regler')];
	assert.deepEqual(parUrgence(points).map(({ sujet }) => cleSujet(sujet)), ['volume', 'musique', 'zones', 'legende', 'fichier']);
});

test('deux erreurs ont chacune leur clé et leur phrase', () => {
	const consigne = { phrase: 'Logo coupé', exemple: null, verification: { type: 'a_regarder' as const }, compte: null, au_repos: false };
	const lecon: Sujet = { type: 'lecon', lecon: 'a' };
	assert.notEqual(cleSujet(lecon), cleSujet({ type: 'lecon', lecon: 'b' }));
	assert.equal(nomSujet(lecon, [{ id: 'a', consigne, creee_le: '2026-12-25T10:00:00Z' }]), 'Logo coupé');
	assert.equal(nomSujet(lecon, []), 'Erreur à ne plus refaire');
});

test('deux constats qui se règlent au même endroit ne donnent qu’un bouton', () => {
	assert.deepEqual(remedes([{ type: 'niveau', lufs: -18.2, voulu: -14, ecart: 1 }, { type: 'crete', crete_db: 0, max_db: -1 }]), ['mesurer']);
	assert.deepEqual(remedes([{ type: 'sans_legende', reseau: 'x' }, { type: 'sans_credit', reseau: 'x', credit: 'c' }]), ['legende']);
	assert.deepEqual(remedes([{ type: 'fige', debut_s: 1, fin_s: 3 }]), []);
});
