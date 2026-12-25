import assert from 'node:assert/strict';
import { test } from 'node:test';
import { choisirDans } from './selection.ts';

const ORDRE = ['a', 'b', 'c', 'd', 'e'];
const RIEN = { ajouter: false, etendre: false };

test('un clic remplace, Cmd ajoute puis retire, Maj prend la suite depuis l’ancre', () => {
	let { choix, ancre } = choisirDans(ORDRE, new Set(['a']), 'a', 'b', RIEN);
	assert.deepEqual([...choix], ['b']);
	({ choix, ancre } = choisirDans(ORDRE, choix, ancre, 'd', { ajouter: true, etendre: false }));
	assert.deepEqual([...choix], ['b', 'd']);
	assert.deepEqual([...choisirDans(ORDRE, choix, ancre, 'd', { ajouter: true, etendre: false }).choix], ['b']);
	const suite = choisirDans(ORDRE, choix, ancre, 'b', { ajouter: false, etendre: true });
	assert.deepEqual([...suite.choix], ['b', 'c', 'd']);
	assert.equal(suite.ancre, 'd');
});
