import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { FichierExamine } from '../../plateforme/contrat/FichierExamine.ts';
import { borner, cadre9x16, formatsPossibles, lireTaille, minimumMo, poidsAvec, raison } from './regles.ts';

const poids = { leger: 40e6, moyen: 20e6, fort: null, minimum: 2_050_000 };
const fichier = (genre: FichierExamine['genre'], suite: Partial<FichierExamine> = {}): FichierExamine => ({ nom: 'a', genre, octets: 84e6, duree_s: 10, largeur: 1920, hauteur: 1080, son: true, affiche: null, poids, ...suite });
const reglage = { force: 'leger', format: 'mp3' } as const;

test('chaque outil ne prend que ce que le moteur accepte', () => {
	assert.equal(raison('vertical', fichier('son'), reglage) !== null, true);
	assert.equal(raison('volume', fichier('video', { son: false }), reglage) !== null, true);
	assert.equal(raison('alleger', fichier('video'), { force: 'fort', format: 'mp3' }) !== null, true);
	assert.equal(raison('alleger', fichier('video'), { force: 'taille', format: 'mp3' }), null);
	assert.equal(raison('extraire', fichier('son'), reglage) !== null, true);
	assert.equal(raison('convertir', fichier('image'), { force: 'leger', format: 'png' }), null);
	assert.deepEqual(formatsPossibles([fichier('son'), fichier('image')]), ['mp3', 'wav', 'm4a', 'jpg', 'png']);
});

test('les poids s’additionnent, la taille minimale est celle du fichier le plus exigeant', () => {
	assert.equal(poidsAvec('leger', [fichier('video'), fichier('video')]), 80e6);
	assert.equal(poidsAvec('fort', [fichier('video')]), null);
	assert.equal(minimumMo([fichier('video'), fichier('image', { poids: null })]), 2.1);
});

test('la taille saisie : vide, virgule ou point, trop petite, illisible', () => {
	assert.deepEqual(lireTaille(' ', 2.1), { type: 'vide' });
	assert.deepEqual(lireTaille('12,5', 2.1), { type: 'juste', octets: 12_500_000 });
	assert.deepEqual(lireTaille('12.5', 2.1), { type: 'juste', octets: 12_500_000 });
	assert.deepEqual(lireTaille('2', 2.1), { type: 'petite' });
	assert.deepEqual(lireTaille('douze', 2.1), { type: 'illisible' });
	assert.deepEqual(lireTaille('1000000', 2.1), { type: 'grande' });
});

test('le cadre reste dans l’image', () => {
	const { l, h } = cadre9x16(1920, 1080);
	assert.equal(h, 1);
	assert.equal(borner(0, l), l / 2);
	assert.equal(borner(1, l), 1 - l / 2);
	assert.equal(borner(0.2, h), 0.5);
});
