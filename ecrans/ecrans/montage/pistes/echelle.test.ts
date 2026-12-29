import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PX_PAR_IMAGE_MAX, deCran, facteurDeMolette, palierDe, porteeDe, suivreLaDuree, toutVoir, versCran, versPx, versS, vueDe, zoomer } from './echelle.ts';

const bornes = { dureeS: 60, largeurPx: 1000, ips: 30 };
const proche = (a: number, b: number, ecart = 1e-9) => assert.ok(Math.abs(a - b) <= ecart, `${a} loin de ${b}`);

test('des secondes aux pixels, et retour', () => {
	const e = { pxParS: 137, gaucheS: 3.2 };
	for (const t of [0, 3.2, 17.033333, 7200]) proche(versS(e, versPx(e, t)), t);
});

test('l’instant sous la souris ne bouge pas', () => {
	const e = { pxParS: 40, gaucheS: 12 };
	for (const facteur of [1.15, 1.5, 6, 1 / 1.15]) proche(versS(zoomer(e, facteur, 420, bornes), 420), versS(e, 420), 0.001);
});

test('de « Voir tout » à 60 pixels par image, jamais au-delà', () => {
	const e = { pxParS: 40, gaucheS: 12 };
	assert.equal(zoomer(e, 1e6, 0, bornes).pxParS, PX_PAR_IMAGE_MAX * 30);
	assert.deepEqual(zoomer(e, 1e-6, 500, bornes), { pxParS: toutVoir(bornes), gaucheS: 0 });
	assert.ok(toutVoir(bornes) * 60 < 1000);
	assert.equal(toutVoir({ ...bornes, dureeS: 0.1 }), PX_PAR_IMAGE_MAX * 30);
});

test('« Voir tout » tient dans la largeur, sans défilement', () => {
	const pxParS = toutVoir(bornes);
	proche(porteeDe(pxParS, bornes) * pxParS, 1000, 1e-6);
	// Agrandi, il reste de la place après le dernier plan.
	assert.ok(porteeDe(100, bornes) > 60);
});

test('un plan raccourci ne change pas l’échelle ; un montage qui déborde ou se vide, si', () => {
	const pxParS = toutVoir(bornes);
	assert.equal(suivreLaDuree(pxParS, { ...bornes, dureeS: 58 }), pxParS);
	assert.equal(suivreLaDuree(pxParS, { ...bornes, dureeS: 70 }), toutVoir({ ...bornes, dureeS: 70 }));
	assert.equal(suivreLaDuree(pxParS, { ...bornes, dureeS: 20 }), toutVoir({ ...bornes, dureeS: 20 }));
});

test('le curseur va d’un bout à l’autre', () => {
	assert.equal(versCran(toutVoir(bornes), bornes), 0);
	proche(versCran(PX_PAR_IMAGE_MAX * 30, bornes), 100);
	proche(versCran(deCran(37, bornes), bornes), 37, 1e-6);
	assert.equal(versCran(1800, { ...bornes, dureeS: 0.1 }), 0);
});

test('un cran de molette fait 15 %, un pincement avance doucement', () => {
	assert.equal(facteurDeMolette({ deltaY: -120, ctrlKey: false }), 1.15);
	proche(facteurDeMolette({ deltaY: 100, ctrlKey: true }), 1 / 1.15);
	assert.ok(facteurDeMolette({ deltaY: -4, ctrlKey: true }) < 1.05);
});

test('ce qui se dessine couvre toujours ce qu’on voit', () => {
	for (const defilePx of [0, 1, 499, 500, 501, 12_345]) {
		const { deS, aS } = vueDe(palierDe(defilePx, 1000), 100, 1000, 1e6);
		assert.ok(deS * 100 <= defilePx && aS * 100 >= defilePx + 1000, `${defilePx}`);
		assert.ok((aS - deS) * 100 <= 2000);
	}
	assert.equal(vueDe(0, 100, 1000, 6).aS, 6);
	assert.equal(palierDe(100, 0), 0);
});
