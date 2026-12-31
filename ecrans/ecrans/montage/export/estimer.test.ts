import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Proportions } from '../../../plateforme/contrat/Proportions.ts';
import { estimer, poidsDuSon } from './estimer.ts';

const en = (proportions: Proportions) => ({ format: { proportions, images_par_s: 30, fond: 'noir' } }) as Montage;

test('24 s en 1080p, 30 images, Conseillée : 48,8 Mo, le son compris', () => {
	assert.deepEqual(estimer(en('9:16'), 24, { taille: '1080p', imagesParS: 30, qualite: 'conseillee' }), { largeur: 1080, hauteur: 1920, octets: 48_768_000 });
});

test('au-delà de 30 images par seconde, l’image pèse moitié plus ; le cadre suit les proportions', () => {
	assert.deepEqual(estimer(en('16:9'), 10, { taille: '4k', imagesParS: 60, qualite: 'legere' }), { largeur: 3840, hauteur: 2160, octets: 45_320_000 });
	assert.equal(estimer(en('1:1'), 0, { taille: '720p', imagesParS: 24, qualite: 'elevee' }).octets, 0);
});

test('le son seul : 256 000 bits par seconde en M4A, six fois plus en WAV', () => {
	assert.equal(poidsDuSon('m4a', 60), 1_920_000);
	assert.equal(poidsDuSon('wav', 60), 11_520_000);
});
