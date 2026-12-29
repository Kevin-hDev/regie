import assert from 'node:assert/strict';
import { test } from 'node:test';
import { appliquer } from '../../../montage/appliquer.ts';
import { MONTAGE_NEUTRE } from '../../../montage/neutre.ts';
import { phrasesVues } from '../../../montage/sousTitres.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { MotDit } from '../../../plateforme/contrat/MotDit.ts';
import { corriger } from './reglerDessus.ts';

/** Un mot par seconde, dans une voix de 20 s posée en un ou plusieurs morceaux : [où, de quand, combien de temps]. */
function monter(texte: string, ...morceaux: [number, number, number][]): Montage {
	const mots = texte.split(' ').map((mot, s) => ({ debut_s: s, fin_s: s + 1, texte: mot }));
	const parties = morceaux.map(([debut_s, depart_s, duree_s], rang) => ({ id: `p${rang}`, morceau: 'v', debut_s, depart_s, duree_s, vitesse: 1, garder_hauteur: true, volume: 0, fondu_debut_s: 0, fondu_fin_s: 0 }));
	return {
		...MONTAGE_NEUTRE, video: 'x', pistes: [{ id: 'voix', sorte: 'voix', coupee: false, parties }],
		medias: [{ id: 'v', nom: 'semis.wav', genre: 'son', mesures: { duree_s: 20, largeur: 0, hauteur: 0, images_par_s: 0, codec_video: null, codec_son: 'pcm' }, origine: { type: 'bibliotheque' } }],
		sous_titres: { ...MONTAGE_NEUTRE.sous_titres, medias: [{ media: 'v', phrases: [{ id: 's', debut_s: 0, fin_s: mots.length, mots, corrigee: false }] }] },
	};
}
const lire = (mots: MotDit[]) => mots.map(({ texte }) => texte).join(' ');
const vues = (montage: Montage) => phrasesVues(montage).map(({ mots }) => lire(mots));
const ecrits = (montage: Montage) => montage.sous_titres.medias[0].phrases[0].mots;
function corrige(montage: Montage, morceau: number, texte: string): Montage {
	const apres = appliquer(montage, true, corriger('v', 's', morceau, texte)(montage) as never);
	assert.ok(typeof apres !== 'string', String(apres));
	return apres;
}

test('une phrase coupée : relue sans y toucher elle n’envoie rien, corrigée elle garde ses mots cachés et leur instant', () => {
	const montage = monter('on sème les radis au printemps', [0, 0, 3]);
	assert.deepEqual(vues(montage), ['on sème les']);
	assert.deepEqual(corriger('v', 's', 0, ' on  sème les ')(montage), []);
	for (const texte of ['on sème des', 'on repique vite tous les', 'semons']) {
		const apres = corrige(montage, 0, texte);
		assert.deepEqual(vues(apres), [texte]);
		assert.deepEqual(ecrits(apres).slice(-3), ecrits(montage).slice(-3), texte);
	}
});

test('une phrase entendue en deux morceaux : chacun ne récrit que ses mots, même quand ils se répètent', () => {
	const montage = monter('oui oui oui oui oui oui', [0, 0, 3], [8, 3, 3]);
	const seconde = corrige(montage, 1, 'non merci');
	assert.deepEqual(vues(seconde), ['oui oui oui', 'non merci']);
	assert.deepEqual(ecrits(seconde).slice(0, 3), ecrits(montage).slice(0, 3));
	assert.deepEqual(vues(corrige(seconde, 0, 'peut-être')), ['peut-être', 'non merci']);
});

test('un mot à cheval sur la coupe : ce qui le remplace se voit en entier', () => {
	const montage = monter('on sème les radis au printemps', [0, 1.4, 2.2]);
	assert.deepEqual(vues(montage), ['sème les radis']);
	assert.deepEqual(vues(corrige(montage, 0, 'j’ai semé hier tous les petits radis')), ['j’ai semé hier tous les petits radis']);
});

test('vidée, elle ne perd que ce qu’on voyait ; sans plus aucun mot, elle part', () => {
	const coupee = monter('on sème les radis', [0, 0, 2]);
	assert.equal(lire(ecrits(corrige(coupee, 0, ' '))), 'les radis');
	assert.deepEqual(corriger('v', 's', 0, '')(monter('on sème', [0, 0, 2])), [{ quoi: 'retirer_phrase', media: 'v', id: 's' }]);
});
