import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MONTAGE_NEUTRE } from '../../../montage/neutre.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { ciblesDessus, couperDessus, tirer } from './gestesDessus.ts';

const film: Dessus = { id: 'd', debut_s: 2, duree_s: 4, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'fondu', depart: 'fondu', contenu: { sorte: 'media', media: 'm', depart_s: 1, largeur: 0.4 } };
const montage: Montage = {
	...MONTAGE_NEUTRE, video: 'v', dessus: [film],
	medias: [{ id: 'm', nom: 'semis.mp4', genre: 'video', mesures: { duree_s: 8, largeur: 1080, hauteur: 1920, images_par_s: 30, codec_video: 'h264', codec_son: null }, origine: { type: 'bibliotheque' } }],
};

test('couper une vidéo posée : la seconde moitié reprend le fichier là où la première s’arrête', () => {
	const voulu = couperDessus(montage, ciblesDessus(montage)[0], 3, 'n');
	assert.ok(typeof voulu !== 'string');
	const [avant, apres] = voulu.changements.map((c) => (c.quoi === 'poser_dessus' ? c.dessus : null));
	assert.deepEqual([avant?.duree_s, avant?.depart, apres?.debut_s, apres?.duree_s, apres?.arrivee], [1, 'aucune', 3, 3, 'aucune']);
	assert.equal(apres?.contenu.sorte === 'media' && apres.contenu.depart_s, 2);
});

test('tirer les bords s’arrête aux bouts du fichier', () => {
	// Le fichier commence 1 s avant ce qu'on voit, et finit à 8 s.
	const debut = tirer(montage, film, 'debut', -5, [], 0);
	assert.deepEqual([debut.debut_s, debut.duree_s], [1, 5]);
	assert.equal(tirer(montage, film, 'fin', 20, [], 0).duree_s, 7);
	assert.equal(tirer(montage, film, 'corps', -5, [], 0).debut_s, 0);
});
