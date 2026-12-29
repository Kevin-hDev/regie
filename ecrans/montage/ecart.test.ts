import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import { appliquer } from './appliquer.ts';
import { ecart } from './ecart.ts';
import { vecteurs } from './vecteurs.ts';

const { avant } = vecteurs<{ avant: Montage }>('vecteurs-changer.json');
const [voix, musique, bruits] = avant.pistes;
const plusLoin = { ...voix.parties[0], debut_s: 7 };

test('on n’envoie que ce qui a changé', () => {
	assert.deepEqual(ecart(avant.pistes, structuredClone(avant.pistes)), []);
	assert.deepEqual(ecart(avant.pistes, [{ ...voix, parties: [plusLoin] }, musique, bruits]), [{ quoi: 'poser_son', piste: 'pv', son: plusLoin }]);
	assert.deepEqual(ecart(avant.pistes, [{ ...voix, parties: [] }, musique, { ...bruits, parties: [...bruits.parties, ...voix.parties] }]), [{ quoi: 'poser_son', piste: 'pb', son: voix.parties[0] }], 'le même son, sur une autre piste');
	assert.deepEqual(ecart(avant.pistes, [voix, { ...musique, coupee: true }, bruits]), [{ quoi: 'poser_piste', id: 'pm', sorte: 'musique', coupee: true }]);
	assert.deepEqual(ecart(avant.pistes, [voix, { ...musique, parties: [] }, bruits]), [{ quoi: 'retirer_son', id: 'm' }]);
});

test('un son changé de piste arrive après sa piste, et le moteur retrouve ce que la page montrait', () => {
	const neuve = { id: 'pn', sorte: 'bruitage', coupee: false, parties: [plusLoin] } as const;
	const voulues = [musique, bruits, { ...neuve, parties: [...neuve.parties] }];
	const changements = ecart(avant.pistes, voulues);
	assert.deepEqual(changements.map(({ quoi }) => quoi), ['poser_piste', 'poser_son']);
	const rendu = appliquer(avant, false, changements);
	assert.ok(typeof rendu !== 'string');
	assert.deepEqual(rendu.pistes, voulues);
});
