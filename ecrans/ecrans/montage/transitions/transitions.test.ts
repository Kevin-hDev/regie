import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MONTAGE_NEUTRE, PLAN_NEUTRE } from '../../../montage/neutre.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { dureeTransition } from '../../../montage/temps.ts';
import { cibleTransition, idTransition, mettrePartout, poserSurCoupe, transitions } from './transitions.ts';

const media = { id: 'm', nom: 'semis.mp4', genre: 'video' as const, origine: { type: 'fichier' as const }, mesures: { duree_s: 30, largeur: 1080, hauteur: 1920, images_par_s: 30, codec_video: 'h264', codec_son: null } };
const plan = (id: string, duree_s: number) => ({ ...PLAN_NEUTRE, id, media: 'm', duree_s });
const montage = { ...MONTAGE_NEUTRE, medias: [media], plans: [plan('a', 4), plan('b', 0.2), plan('c', 6)] } as unknown as Montage;

test('la transition va sur la coupe la plus proche du trait', () => {
	assert.equal(poserSurCoupe(montage, 0, 'fondu')!.choisi, idTransition('a'));
	assert.equal(poserSurCoupe(montage, 9, 'zoom')!.choisi, idTransition('b'));
	assert.equal(poserSurCoupe({ ...montage, plans: [plan('a', 4)] }, 1, 'fondu'), null);
});

test('celle du dernier plan n’a pas de coupe, et la durée ne dépasse aucun des deux plans', () => {
	const une = { sorte: 'volet' as const, duree_s: 1 };
	const pose = { ...montage, plans: montage.plans.map((un) => ({ ...un, transition: une })) };
	assert.deepEqual(transitions(pose).map(({ id }) => id), [idTransition('a'), idTransition('b')]);
	assert.equal(cibleTransition(pose, idTransition('c')), null);
	assert.equal(dureeTransition(pose, 0), 0.2);
	assert.equal(dureeTransition(pose, 2), 0);
	assert.equal(mettrePartout(montage, une).length, 2);
	assert.equal(mettrePartout(pose, une).length, 0);
});
