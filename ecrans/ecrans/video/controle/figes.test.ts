import assert from 'node:assert/strict';
import { test } from 'node:test';
import { placer } from './figes.ts';

const passages = (...debuts: number[]) => debuts.map((debut_s) => ({ debut_s, fin_s: debut_s + 1 }));
const sansRecouvrir = (places: ReturnType<typeof placer>, largeur: number) => places.every(({ gauche, large }, rang) => gauche >= -0.001 && large > 0 && gauche + large <= (places[rang + 1]?.gauche ?? largeur) + 0.001);

test('une marque part de sa seconde, et sa largeur suit la durée du passage', () => {
	assert.deepEqual(placer([{ debut_s: 10, fin_s: 20 }], 100, 1000, 24), [{ gauche: 100, large: 100 }]);
	assert.deepEqual(placer(passages(50), 100, 1000, 24), [{ gauche: 500, large: 24 }]);
});

test('des marques trop proches s’écartent, au début, au milieu et tout au bout', () => {
	for (const debuts of [[0, 0.5, 1], [50, 50.2, 50.4], [98, 98.5, 99]]) {
		const places = placer(passages(...debuts), 100, 1000, 24);
		assert.ok(sansRecouvrir(places, 1000), JSON.stringify(places));
		assert.ok(places.every(({ large }) => large >= 24 - 0.001));
	}
});

test('deux cents passages sur une bande étroite : chacun garde sa part', () => {
	const places = placer(passages(...Array.from({ length: 200 }, (_, rang) => rang / 10)), 600, 400, 24);
	assert.ok(sansRecouvrir(places, 400));
	assert.ok(places.every(({ large }) => large >= 2 - 0.001));
});

test('avant que la bande ait une taille, rien ne casse', () => {
	assert.deepEqual(placer(passages(1), 0, 0, 24), [{ gauche: 0, large: 0 }]);
	assert.deepEqual(placer([], 10, 100, 24), []);
});
