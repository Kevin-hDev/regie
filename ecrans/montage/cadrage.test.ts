import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { CadragePlan } from '../plateforme/contrat/CadragePlan.ts';
import { cadrage, type Taille } from './cadrage.ts';

const paysage = { l: 1920, h: 1080 };
const debout = { l: 1080, h: 1920 };
const neutre: CadragePlan = { mode: 'remplir', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir: false, coupe: { gauche: 0, haut: 0, droite: 0, bas: 0 } };
const matrice = (suite: Partial<CadragePlan>, source: Taille = paysage, cadre: Taille = debout) => cadrage({ ...neutre, ...suite }, source, cadre).matrice.map((valeur) => Number(valeur.toFixed(4)) + 0);

test('Remplir couvre le cadre, Tout montrer y tient, et le zoom s’y ajoute', () => {
	const echelle = (mode: CadragePlan['mode']) => (matrice({ mode })[0] / paysage.l).toFixed(4);
	assert.deepEqual([echelle('remplir'), echelle('tout_montrer')], ['1.7778', '0.5625']);
	assert.deepEqual(matrice({}), [3413.3333, 0, 0, 1920, 540, 960]);
	assert.deepEqual(matrice({ mode: 'tout_montrer' }), [1080, 0, 0, 607.5, 540, 960]);
	assert.deepEqual(matrice({ mode: 'tout_montrer', zoom: 2 }), [2160, 0, 0, 1215, 540, 960]);
	assert.deepEqual(matrice({ x: 0.5, y: -0.25 }).slice(4), [1080, 480]);
});

test('les mêmes parts du cadre à toutes les définitions, et pour une copie légère', () => {
	const cadre = { mode: 'tout_montrer', zoom: 1.3, rotation: 30, x: 0.1, y: 0.2 } as const;
	const petit = matrice(cadre, paysage, { l: 540, h: 960 });
	assert.deepEqual(petit.map((valeur) => Math.round(valeur * 2 * 100)), matrice(cadre).map((valeur) => Math.round(valeur * 100)));
	assert.deepEqual(matrice(cadre, { l: 960, h: 540 }), matrice(cadre));
});

test('la rotation tourne vers la droite, le miroir retourne avant elle', () => {
	assert.deepEqual(matrice({ mode: 'tout_montrer', rotation: 90 }), [0, 1080, -607.5, 0, 540, 960]);
	assert.deepEqual(matrice({ mode: 'tout_montrer', rotation: 90, miroir: true }), [0, -1080, -607.5, 0, 540, 960]);
});

test('ce qu’on coupe ne compte plus dans la taille de l’image', () => {
	const carre = cadrage({ ...neutre, coupe: { gauche: 0.25, haut: 0, droite: 0.25, bas: 0.5 } }, paysage, debout);
	assert.deepEqual(carre.coupe, { x: 0.25, y: 0, l: 0.5, h: 0.5 });
	assert.ok(Math.abs(carre.matrice[0] / carre.matrice[3] - 960 / 540) < 1e-9);
	assert.ok(Math.abs(carre.matrice[3] - 1920) < 1e-9);
});
