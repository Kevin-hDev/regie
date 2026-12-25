import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ajouterPoint, deplacerPoint, recouper, retirerPoint } from './volume.ts';

test('un point se pose au volume qu’on entend déjà, 20 au plus', () => {
	assert.deepEqual(ajouterPoint(-19, 4, 10), { volume: [{ t: 0, db: -19 }, { t: 4, db: -19 }], rang: 1 });
	assert.deepEqual(ajouterPoint(-19, 0, 10), { volume: [{ t: 0, db: -19 }, { t: 10, db: -19 }], rang: 0 });
	const ligne = [{ t: 0, db: -20 }, { t: 10, db: -10 }];
	assert.deepEqual(ajouterPoint(ligne, 5, 10), { volume: [ligne[0], { t: 5, db: -15 }, ligne[1]], rang: 1 });
	assert.equal(ajouterPoint(ligne, 10, 10), null, 'il y en a déjà un là');
	const pleine = Array.from({ length: 20 }, (_, n) => ({ t: n, db: 0 }));
	assert.equal(ajouterPoint(pleine, 0.5, 30), null);
});

test('un point reste entre ses voisins et dans les bornes', () => {
	const points = [{ t: 0, db: 0 }, { t: 5, db: 0 }, { t: 10, db: 0 }];
	assert.deepEqual(deplacerPoint(points, 1, 99, 99, 12)[1], { t: 9.95, db: 10 });
	assert.deepEqual(deplacerPoint(points, 1, -1, -99, 12)[1], { t: 0.05, db: -40 });
	assert.equal(deplacerPoint(points, 2, 99, -3.26, 12)[2].t, 12);
	assert.equal(deplacerPoint(points, 2, 99, -3.26, 12)[2].db, -3.5);
	assert.equal(retirerPoint(points.slice(0, 2), 0), 0, 'à un seul point, le volume redevient constant');
	assert.equal((retirerPoint(points, 0) as unknown[]).length, 2);
});

test('recoupée, la ligne garde son allure', () => {
	const ligne = [{ t: 0, db: -20 }, { t: 10, db: -10 }];
	assert.deepEqual(recouper(ligne, 2, 6), [{ t: 0, db: -18 }, { t: 4, db: -14 }]);
	assert.deepEqual(recouper(ligne, -3), [{ t: 3, db: -20 }, { t: 13, db: -10 }]);
	assert.equal(recouper(ligne, 12), -10, 'après le dernier point, il n’y a plus de ligne');
	assert.equal(recouper(-7, 2, 6), -7);
});
