import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { cibles } from './gestes.ts';
import { pasDuGroupe, tirerGroupe } from './glisserGroupe.ts';
import { montageJoue, pisteJouee, planJoue, sonJoue } from './montageJoue.ts';

// a 0-4, b 4-10, c 10-15, d 15-19.
const montage = montageJoue({
	plans: [planJoue('a', 'm'), planJoue('b', 'm', { duree_s: 6 }), planJoue('c', 'photo', { duree_s: 5 }), planJoue('d', 'photo')],
	pistes: [pisteJouee('v', 'voix', sonJoue('v1', 1, 2), sonJoue('v2', 5, 3)), pisteJouee('mu', 'musique', sonJoue('mus', 0, 15))],
});
const tire = (choisis: Id[], id: Id, ecartS: number, suite = {}, de = montage) => tirerGroupe(de, true, new Set(choisis), { id, ecartS, lectureS: 100, seuilS: 0, idPiste: (source) => `${source}-neuve`, ...suite });
function apres(changements: ChangementMontage[] | string, de: Montage = montage): Montage {
	assert.ok(typeof changements !== 'string', `${changements}`);
	const suite = appliquer(de, true, changements);
	assert.ok(typeof suite !== 'string', `${suite}`);
	return suite;
}
const ordre = ({ plans }: Montage) => plans.map(({ id }) => id).join('');
const debut = (de: Montage, id: Id) => cibles(de).find((un) => un.id === id)!.debutS;

test('sans plan, tout suit la main du même écart, et s’arrête quand le premier touche 0', () => {
	const plusLoin = apres(tire(['v1', 'v2'], 'v2', 2.5));
	assert.deepEqual([debut(plusLoin, 'v1'), debut(plusLoin, 'v2'), debut(plusLoin, 'mus')], [3.5, 7.5, 0]);
	const auDebut = apres(tire(['v1', 'v2'], 'v2', -4));
	assert.deepEqual([debut(auDebut, 'v1'), debut(auDebut, 'v2')], [0, 4]);
	// Une musique posée après la fin ne s'entendrait plus : elle arrête le groupe juste avant.
	assert.ok(debut(apres(tire(['v1', 'mus'], 'v1', 60)), 'mus') < 19);
});

test('le bord de celui qu’on tient se colle, les autres suivent', () => {
	const colle = apres(tire(['v1', 'v2'], 'v1', 2.9, { seuilS: 0.2 }));
	assert.deepEqual([debut(colle, 'v1'), debut(colle, 'v2')], [4, 8]);
	// v1 finit à 3 s : tiré de 0,9 s, c'est sa fin qui touche le bord de « b ».
	const parLaFin = apres(tire(['v1', 'v2'], 'v1', 0.9, { seuilS: 0.2 }));
	assert.deepEqual([debut(parLaFin, 'v1'), debut(parLaFin, 'v2')], [2, 6]);
});

test('les plans passent ensemble, dans leur ordre, et le reste du groupe les suit', () => {
	const loin = apres(tire(['a', 'b', 'v2'], 'a', 9));
	assert.deepEqual([ordre(loin), debut(loin, 'a'), debut(loin, 'v2'), debut(loin, 'v1')], ['cdab', 9, 14, 10]);
	assert.equal(ordre(apres(tire(['a', 'c'], 'c', 3))), 'bdac');
	assert.equal(ordre(apres(tire(['c', 'd'], 'd', -20))), 'cdab');
});

test('des plans choisis de loin en loin ne se rassemblent pas au premier frémissement', () => {
	for (const id of ['a', 'c']) for (const ecart of [-0.5, 0, 0.5]) assert.deepEqual(tire(['a', 'c'], id, ecart), []);
});

test('tenu par un son, les plans attendent et le son suit la main ; puis tout passe ensemble', () => {
	const peu = apres(tire(['b', 'v2'], 'v2', 1));
	assert.deepEqual([ordre(peu), debut(peu, 'v2')], ['abcd', 6]);
	const loin = apres(tire(['b', 'v2'], 'v2', 4));
	assert.deepEqual([ordre(loin), debut(loin, 'b'), debut(loin, 'v2')], ['acbd', 9, 10]);
});

test('on envoie le moins de passages possible', () => {
	const cent = montageJoue({ plans: Array.from({ length: 100 }, (_, rang) => planJoue(`p${rang}`, 'photo', { duree_s: 1 })) });
	const choisis = cent.plans.slice(0, 90).map(({ id }) => id);
	const voulu = tire(choisis, 'p0', 1, {}, cent);
	assert.ok(typeof voulu !== 'string');
	assert.equal(voulu.length, 1);
	assert.equal(apres(voulu, cent).plans[0].id, 'p90');
});

test('au clavier, touche tenue : une voix passée sur une piste neuve ne fait pas sauter le groupe', () => {
	const plein = montageJoue({ plans: montage.plans, pistes: [pisteJouee('v', 'voix', sonJoue('v1', 1, 2), sonJoue('x', 3, 0.5)), pisteJouee('w', 'voix', sonJoue('y', 3, 0.5), sonJoue('w1', 10, 2))] });
	const pas = (montre: Montage, dx: number) => { const voulu = pasDuGroupe(plein, montre, true, new Set(['v1', 'w1']), dx, (source) => `${source}-neuve`); assert.ok(typeof voulu !== 'string', `${voulu}`); return apres(voulu.changements, plein); };
	const avance = pas(plein, 45);
	assert.deepEqual(avance.pistes.map(({ id }) => id), ['v', 'w', 'v-neuve']);
	const encore = pas(avance, 15);
	assert.deepEqual([debut(encore, 'v1'), debut(encore, 'w1')], [3, 12]);
});

test('au clavier : les plans d’un rang, ensemble ; sans plan, d’une image, touche tenue comprise', () => {
	const pas = (choisis: Id[], montre: Montage, dx: number) => { const voulu = pasDuGroupe(montage, montre, true, new Set(choisis), dx, (source) => source); assert.ok(typeof voulu !== 'string', `${voulu}`); return apres(voulu.changements); };
	const un = pas(['a', 'b'], montage, 1);
	assert.equal(ordre(un), 'cabd');
	assert.equal(ordre(pas(['a', 'b'], un, 1)), 'cdab');
	assert.equal(ordre(pas(['a', 'b'], un, -1)), 'abcd');
	const avance = pas(['v1', 'v2'], montage, 1);
	assert.ok(Math.abs(debut(pas(['v1', 'v2'], avance, 1), 'v2') - 5 - 2 / 30) < 1e-9);
	assert.equal(pasDuGroupe(montage, montage, true, new Set(['parti', 'aussi']), 1, (source) => source), 'choisir_dabord');
});
