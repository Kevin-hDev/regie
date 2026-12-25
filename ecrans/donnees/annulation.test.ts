import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ActionPassee } from '../plateforme/contrat/ActionPassee.ts';
import { aAnnuler, aRetablir } from './annulation.ts';
import { aSonTour } from './envois.ts';

const passee = (id: string, annulee = false, annulable = true): ActionPassee => ({ id, le: '2026-01-01T10:00:00Z', quoi: id, video: 'v', par: 'utilisateur', annulable, annulee });

test('⌘Z vise la dernière action faite, et saute celles qui ne s’annulent plus', () => {
	assert.equal(aAnnuler([passee('3'), passee('2')])?.id, '3');
	assert.equal(aAnnuler([passee('3', true), passee('pose', false, false), passee('2')])?.id, '2');
	assert.equal(aAnnuler([passee('3', true)]), undefined);
	assert.equal(aAnnuler([]), undefined);
});

test('⇧⌘Z refait dans l’ordre inverse de ce qui vient d’être défait', () => {
	assert.equal(aRetablir([passee('3', true), passee('2', true), passee('1')])?.id, '2');
	assert.equal(aRetablir([passee('3', true), passee('2', true)])?.id, '2');
	assert.equal(aRetablir([passee('3'), passee('2', true), passee('1', true)])?.id, '2', 'annulée depuis son avis, plus loin dans la liste');
	assert.equal(aRetablir([passee('3'), passee('2')]), undefined);
	assert.equal(aRetablir([passee('3', true, false)]), undefined, 'la même chose a encore changé depuis');
});

test('une vidéo envoie une chose à la fois, même après un échec, et n’attend pas les autres', async () => {
	const ordre: string[] = [];
	let finir = () => {};
	const lente = aSonTour('v', () => new Promise<void>((resolve) => { ordre.push('1 part'); finir = () => { ordre.push('1 finit'); resolve(); }; }));
	const ratee = aSonTour('v', async () => { ordre.push('2'); throw new Error('refus'); });
	const apres = aSonTour('v', async () => { ordre.push('3'); return 'rendu'; });
	await aSonTour('autre', async () => { ordre.push('autre'); });
	assert.deepEqual(ordre, ['1 part', 'autre']);
	finir();
	await lente;
	await assert.rejects(ratee, /refus/);
	assert.equal(await apres, 'rendu');
	assert.deepEqual(ordre, ['1 part', 'autre', '1 finit', '2', '3']);
});
