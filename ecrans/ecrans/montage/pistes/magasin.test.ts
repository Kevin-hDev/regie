import assert from 'node:assert/strict';
import { test } from 'node:test';
import { magasin } from './magasin.ts';

const unTour = () => new Promise((suite) => setTimeout(suite));

test('un fichier ne se lit qu\'une fois, et prévient quand il arrive', async () => {
	const demandes: string[] = [];
	const { lire, suivre } = magasin(async (adresse) => { demandes.push(adresse); return adresse.length; }, 10);
	let prevenu = 0;
	suivre(() => { prevenu += 1; });
	assert.equal(lire('semis'), null);
	assert.equal(lire('semis'), null);
	await unTour();
	assert.equal(lire('semis'), 5);
	assert.deepEqual([demandes, prevenu], [['semis'], 1]);
});

test('illisible, il n\'est pas redemandé à chaque dessin', async (t) => {
	const trace = t.mock.method(console, 'warn', () => undefined);
	let demandes = 0;
	const { lire } = magasin(async () => { demandes += 1; throw new Error('absent'); }, 10);
	lire('semis');
	await unTour();
	assert.equal(lire('semis'), null);
	assert.deepEqual([demandes, trace.mock.callCount()], [1, 1]);
});

test('le magasin ne grossit pas sans fin', async () => {
	const demandes: string[] = [];
	const { lire } = magasin(async (adresse) => { demandes.push(adresse); return adresse; }, 2);
	for (const adresse of ['a', 'b', 'c']) lire(adresse);
	await unTour();
	assert.deepEqual([lire('b'), lire('c')], ['b', 'c']);
	assert.equal(lire('a'), null);
	assert.deepEqual(demandes, ['a', 'b', 'c', 'a']);
});

test('fermé, il ne prévient plus personne', async () => {
	const { lire, suivre, fermer } = magasin(async (adresse) => adresse, 2);
	suivre(() => assert.fail('prévenu après la fermeture'));
	lire('a');
	fermer();
	await unTour();
	assert.equal(lire('a'), null);
});
