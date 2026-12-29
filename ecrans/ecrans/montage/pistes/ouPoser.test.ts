import assert from 'node:assert/strict';
import { test } from 'node:test';
import { montageJoue, pisteJouee, sonJoue } from './montageJoue.ts';
import { ouPoser, pisteLibre, type Apporte } from './ouPoser.ts';

// Trois plans : 0 à 4 s, 4 à 10 s, 10 à 15 s. Une musique de 2 à 6 s, une piste de voix coupée.
const montage = montageJoue({ pistes: [{ ...pisteJouee('v', 'voix'), coupee: true }, pisteJouee('m1', 'musique', sonJoue('s', 2, 4)), pisteJouee('m2', 'musique', sonJoue('u', 0, 1))] });
const ajout = { type: 'element', element: 'e' } as const;
const plan: Apporte = { nom: 'semis', ajout, genre: 'plan' };
const son = (dureeS: number, sorte: 'musique' | 'voix' = 'musique'): Apporte => ({ nom: 'pluie', ajout, genre: 'son', sorte, dureeS });

test('une image va à la coupe la plus proche, jamais au milieu d’un plan', () => {
	assert.deepEqual([0.5, 3, 6.9, 7.1, 99].map((t) => ouPoser(montage, plan, t, [], 0).instantS), [0, 4, 4, 10, 15]);
});
test('un son se pose sur la première piste libre de sa sorte, sinon sur une nouvelle', () => {
	assert.deepEqual(ouPoser(montage, son(2), 6, [], 0), { instantS: 6, son: { sorte: 'musique', piste: 'm1', finS: 8 } });
	assert.deepEqual(ouPoser(montage, son(2), 3, [], 0).son?.piste, 'm2');
	assert.deepEqual(ouPoser(montage, son(4), 0.5, [], 0).son?.piste, null);
	assert.equal(pisteLibre(montage, 'voix', 0, 1), null, 'une piste coupée ne se prend pas');
});
test('une musique posée après la fin part du début : là-bas, elle ne s’entendrait pas', () => {
	assert.deepEqual([14.8, 15, 40].map((t) => ouPoser(montage, son(180), t, [], 0).instantS), [14.8, 0, 0]);
	assert.equal(ouPoser(montage, son(2, 'voix'), 40, [], 0).instantS, 40, 'une voix, elle, fait durer le montage');
	assert.equal(ouPoser(montageJoue({ plans: [], pistes: [] }), son(180), 5, [], 0).instantS, 5, 'seule, elle aussi');
});
test('un son tombe sur une image, colle à l’aimant voisin et ne dépasse pas la fin du montage', () => {
	assert.equal(ouPoser(montage, son(1), 6.017, [], 0).instantS, 181 / 30);
	assert.equal(ouPoser(montage, son(1), 9.9, [10], 0.2).instantS, 10);
	assert.equal(ouPoser(montage, son(1), 9.7, [10], 0.2).instantS, 9.7);
	assert.equal(ouPoser(montage, son(40), 12, [], 0).son?.finS, 15);
	assert.equal(ouPoser(montage, son(1), -3, [], 0).instantS, 0);
});
