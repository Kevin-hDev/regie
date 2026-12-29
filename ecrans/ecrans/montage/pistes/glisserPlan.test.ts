import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { montageJoue, planJoue } from './montageJoue.ts';
import { rangVise, rogner, tirerPlan } from './glisserPlan.ts';

test('un plan se pose là où on le tient', () => {
	const durees = [4, 6, 5];
	assert.equal(rangVise(durees, 0, 11), 2);
	// Son milieu tenu à 11 s : son début est à 9.
	assert.equal(rangVise(durees, 0, 9), 2);
	assert.equal(rangVise(durees, 0, 4), 1);
	assert.equal(rangVise(durees, 0, 2.9), 0);
	assert.equal(rangVise(durees, 2, 10), 2);
	assert.equal(rangVise(durees, 2, 6.9), 1);
	assert.equal(rangVise(durees, 2, -3), 0);
	// Là où il serait posé, il est à la place qu'il tient : le lâcher ne le fait pas sauter.
	assert.equal(rangVise(durees, 1, 4), 1);
});

test('un bout s’arrête à la plus courte durée et au bout du fichier', () => {
	const plan = planJoue('p', 'm', { debut_s: 2, duree_s: 3 });
	assert.equal(rogner(plan, 'fin', 1, 8, 30).duree_s, 4);
	assert.equal(rogner(plan, 'fin', 99, 8, 30).duree_s, 6);
	assert.equal(rogner(plan, 'fin', -99, 8, 30).duree_s, 0.1);
	const { debut_s, duree_s } = rogner(plan, 'debut', 1, 8, 30);
	assert.deepEqual([debut_s, duree_s], [3, 2]);
	assert.deepEqual([rogner(plan, 'debut', -99, 8, 30).debut_s, rogner(plan, 'debut', -99, 8, 30).duree_s], [0, 5]);
	assert.equal(rogner(plan, 'debut', 99, 8, 30).duree_s, 0.1);
	assert.equal(rogner(plan, 'debut', 99, 8, 24).duree_s, 0.125);
});

test('un plan accéléré ou ralenti garde l’autre bout où il est, et va jusqu’au bout de son fichier', () => {
	const vite = planJoue('p', 'm', { debut_s: 2, duree_s: 2, vitesse: 2 });
	const debut = rogner(vite, 'debut', 1, 8, 30);
	assert.deepEqual([debut.debut_s, debut.duree_s], [4, 1]);
	assert.deepEqual([rogner(vite, 'debut', -99, 8, 30).debut_s, rogner(vite, 'debut', -99, 8, 30).duree_s], [0, 3]);
	assert.equal(rogner(vite, 'fin', 99, 8, 30).duree_s, 3);
	assert.equal(rogner({ ...vite, vitesse: 0.5 }, 'fin', 99, 8, 30).duree_s, 12);
});

test('une photo s’allonge des deux côtés', () => {
	const photo = planJoue('p', 'photo', { duree_s: 3 });
	assert.equal(rogner(photo, 'fin', 50, Infinity, 30).duree_s, 53);
	assert.deepEqual([rogner(photo, 'debut', -2, Infinity, 30).debut_s, rogner(photo, 'debut', -2, Infinity, 30).duree_s], [0, 5]);
});

test('le volume suit la partie gardée', () => {
	const plan = planJoue('p', 'm', { duree_s: 4, volume: [{ t: 0, db: -20 }, { t: 4, db: 0 }] });
	assert.deepEqual(rogner(plan, 'debut', 2, 8, 30).volume, [{ t: 0, db: -10 }, { t: 2, db: 0 }]);
});

test('tirer un plan : son rang, son bout collé au trait, ou rien s’il revient', () => {
	const montage: Montage = montageJoue({ plans: [planJoue('a', 'm', { duree_s: 4 }), planJoue('b', 'm', { duree_s: 6 }), planJoue('c', 'm', { duree_s: 5 })] });
	const tirage = { id: 'a', aimants: [2.9], seuilS: 0.2 };
	assert.deepEqual(tirerPlan(montage, { ...tirage, prise: 'corps', ecartS: 9 }).map((c) => 'rang' in c && c.rang), [2]);
	assert.deepEqual(tirerPlan(montage, { ...tirage, prise: 'corps', ecartS: 0.5 }), []);
	const colle = tirerPlan(montage, { ...tirage, prise: 'fin', ecartS: -1 });
	assert.ok(colle[0].quoi === 'poser_plan' && colle[0].plan.duree_s === 2.9);
	const libre = tirerPlan(montage, { ...tirage, prise: 'fin', ecartS: -1, seuilS: 0 });
	assert.ok(libre[0].quoi === 'poser_plan' && libre[0].plan.duree_s === 3);
	assert.deepEqual(tirerPlan(montage, { ...tirage, id: 'parti', prise: 'corps', ecartS: 9 }), []);
	assert.ok(typeof appliquer(montage, true, colle) !== 'string');
});
