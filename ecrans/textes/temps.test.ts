import assert from 'node:assert/strict';
import { test } from 'node:test';
import { duree, heure, horloge, poids } from './temps.ts';

test('les heures paraissent au-delà d’une heure, ou quand la vidéo est longue', () => {
	assert.equal(horloge(63), '1:03');
	assert.equal(horloge(63.44, { dixieme: true }), '1:03,4');
	assert.equal(horloge(3723.45, { dixieme: true }), '1:02:03,5');
	assert.equal(horloge(5, { long: true }), '0:00:05');
	assert.deepEqual([duree(57.655), horloge(57.655)], ['57\u00a0s', '0:57']);
	assert.equal(duree(0.7), '1\u00a0s');
	assert.equal(horloge(43_200), '12:00:00');
});

test('un poids garde une unité qui se lit', () => {
	assert.deepEqual([0, 300, 340_000, 999_999, 1_250_000, 12_400_000, 4_200_000_000].map(poids), ['0 Ko', '1 Ko', '340 Ko', '999 Ko', '1,3 Mo', '12 Mo', '4,2 Go'].map((texte) => texte.replace(' ', '\u00a0')));
});

test('l’heure est celle de l’ordinateur', () => assert.equal(heure(new Date(2026, 5, 1, 9, 5)), '9\u00a0h\u00a005'));
