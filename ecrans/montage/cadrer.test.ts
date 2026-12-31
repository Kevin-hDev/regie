import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { CadragePlan } from '../plateforme/contrat/CadragePlan.ts';
import { agrandi, bordDuFichier, coins, coupeMax, couperBord, cranDuZoom, deplace, enDemiTours, enEntier, etendue, SANS_COUPE, zoomDuCran } from './cadrer.ts';

const DEBOUT = { l: 9, h: 16 };
const COUCHE = { l: 16, h: 9 };
const CADRE = { l: 9 / 16, h: 1 };
const cadrage = (suite: Partial<CadragePlan> = {}): CadragePlan => ({ mode: 'remplir', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir: false, coupe: SANS_COUPE, ...suite });
const auCentieme = (valeurs: object) => JSON.parse(JSON.stringify(valeurs, (_, un: unknown) => (typeof un === 'number' ? Math.round(un * 100) / 100 + 0 : un)));
const RIEN = [0, 0] as const;

test('un plan de la forme du cadre a ses coins sur les siens, et les garde retourné', () => {
	for (const miroir of [false, true]) assert.deepEqual(auCentieme(etendue(coins(cadrage({ miroir }), DEBOUT, CADRE))), { gauche: 0, droite: 1, haut: 0, bas: 1 });
	assert.deepEqual(auCentieme(etendue(coins(cadrage({ zoom: 0.5, x: 0.1, y: -0.2 }), DEBOUT, CADRE))), { gauche: 0.35, droite: 0.85, haut: 0.05, bas: 0.55 });
});

test('couché dans un cadre debout : « Tout montrer » laisse voir le fond, un quart de tour échange ses côtés', () => {
	const large = etendue(coins(cadrage({ mode: 'tout_montrer' }), COUCHE, CADRE));
	assert.deepEqual(auCentieme(large), { gauche: 0, droite: 1, haut: 0.34, bas: 0.66 });
	const tourne = etendue(coins(cadrage({ mode: 'tout_montrer', rotation: 90 }), COUCHE, CADRE));
	assert.equal(auCentieme([(tourne.droite - tourne.gauche) * CADRE.l])[0], auCentieme([large.bas - large.haut])[0]);
});

test('tiré, un plan se colle au centre et aux bords, sauf aimant éteint, et ne se perd pas', () => {
	const petit = cadrage({ zoom: 0.5 });
	const points = coins(petit, DEBOUT, CADRE);
	const seuil = [0.03, 0.03] as const;
	assert.deepEqual(deplace(petit, points, [0.02, 0.1], seuil), { x: 0, y: 0.1 }, 'le centre');
	assert.deepEqual(deplace(petit, points, [0.24, -0.26], seuil), { x: 0.25, y: -0.25 }, 'les bords');
	assert.deepEqual(deplace(petit, points, [0.24, -0.26], RIEN), { x: 0.24, y: -0.26 }, 'aimant éteint');
	assert.deepEqual(deplace(petit, points, [9, -9], RIEN), { x: 2, y: -2 });
});

test('un coin tiré agrandit, s’arrête à 100 % et quand un bord touche le cadre, et reste permis', () => {
	const petit = cadrage({ zoom: 0.5, x: 0.1 });
	const points = coins(petit, DEBOUT, CADRE);
	assert.deepEqual(agrandi(petit, points, 1.5, 0), { zoom: 0.75 });
	assert.deepEqual(agrandi(petit, points, 1.97, 0.05), { zoom: 1 });
	assert.deepEqual(agrandi(petit, points, 1.58, 0.05), { zoom: 0.8 }, 'son bord droit est sur celui du cadre');
	assert.deepEqual([agrandi(petit, points, 100, 0).zoom, agrandi(petit, points, 0, 0).zoom], [10, 0.1]);
});

test('un bord enlevé laisse toujours de l’image, et ne touche pas aux autres', () => {
	const coupe = { gauche: 0.1, haut: 0.2, droite: 0.5, bas: 0 };
	assert.deepEqual(couperBord(coupe, 'gauche', 0.3), { ...coupe, gauche: 0.3 });
	assert.deepEqual(couperBord(coupe, 'gauche', 0.9), { ...coupe, gauche: 0.45 });
	assert.deepEqual([coupeMax(coupe, 'bas'), coupeMax(SANS_COUPE, 'haut'), couperBord(coupe, 'haut', -1).haut], [0.75, 0.9, 0]);
	assert.deepEqual([bordDuFichier('gauche', true), bordDuFichier('haut', true), bordDuFichier('gauche', false)], ['droite', 'haut', 'gauche']);
	assert.deepEqual(enEntier(cadrage({ zoom: 3, x: 1, miroir: true, coupe })), cadrage({ mode: 'tout_montrer', miroir: true }));
});

test('les curseurs : 100 % au milieu, les bouts exacts, et jamais plus d’un demi-tour', () => {
	assert.deepEqual([0.1, 1, 10].map(cranDuZoom), [-100, 0, 100]);
	assert.deepEqual([-100, 0, 30, 100].map(zoomDuCran), [0.1, 1, 2, 10]);
	assert.deepEqual([270, -270, 180, -360, 45].map(enDemiTours), [-90, 90, 180, 0, 45]);
});
