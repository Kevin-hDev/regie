import assert from 'node:assert/strict';
import { test } from 'node:test';
import { appliquer } from '../../../montage/appliquer.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { montageJoue, pisteJouee, planJoue, sonJoue } from '../pistes/montageJoue.ts';
import { reglerCadrage, reglerFormat, reglerPlan, reglerSon, type Calcul } from './regler.ts';

const apres = (montage: Montage, calcul: Calcul<string & {}>): Montage => {
	const changements = calcul(montage);
	assert.ok(typeof changements !== 'string', String(changements));
	const fait = appliquer(montage, true, changements);
	assert.ok(typeof fait !== 'string', String(fait));
	return fait;
};

test('un réglage ne touche que son champ : ce qu’une IA a changé dans le même plan reste', () => {
	const calcul = reglerCadrage('a', () => ({ zoom: 2 }));
	const change = montageJoue({ plans: [planJoue('b', 'm'), planJoue('a', 'm', { duree_s: 2, volume: -6, cadrage: { ...planJoue('a', 'm').cadrage, rotation: 90 } })] });
	const { plans } = apres(change, calcul);
	assert.deepEqual(plans.map(({ id }) => id), ['b', 'a'], 'il garde sa place');
	assert.deepEqual([plans[1].duree_s, plans[1].volume, plans[1].cadrage.rotation, plans[1].cadrage.zoom], [2, -6, 90, 2]);
});

test('rien de neuf, ou plus rien à régler : aucun changement', () => {
	const montage = montageJoue({ pistes: [pisteJouee('p', 'musique', sonJoue('s', 0, 10))] });
	assert.deepEqual(reglerPlan('a', () => ({ muet: false }))(montage), []);
	assert.deepEqual(reglerPlan('parti', () => ({ muet: true }))(montage), []);
	assert.deepEqual(reglerSon('parti', 'musique', { volume: 0 })(montage), []);
	assert.deepEqual(reglerFormat({ fond: 'noir' })(montage), []);
});

test('le format change sans toucher aux plans', () => {
	const montage = montageJoue();
	const fait = apres(montage, reglerFormat({ proportions: '16:9' }));
	assert.deepEqual(fait.format, { ...montage.format, proportions: '16:9' });
	assert.deepEqual(fait.plans, montage.plans);
});

test('« Baisser sous la voix » s’allume et s’éteint, et un son garde ses voisins', () => {
	const montage = montageJoue({ pistes: [pisteJouee('v', 'voix', sonJoue('u', 1, 2)), pisteJouee('p', 'musique', sonJoue('s', 0, 4), sonJoue('t', 5, 4))] });
	const allume = apres(montage, reglerSon('s', 'musique', { baisse_db: 10 }));
	assert.deepEqual(allume.pistes[1].parties.map(({ id, baisse_db }) => [id, baisse_db]), [['s', 10], ['t', undefined]]);
	assert.deepEqual(allume.pistes[0], montage.pistes[0]);
	assert.equal(apres(allume, reglerSon('s', 'musique', { baisse_db: undefined })).pistes[1].parties[0].baisse_db, undefined);
});
