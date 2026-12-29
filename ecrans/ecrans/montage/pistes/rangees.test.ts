import assert from 'node:assert/strict';
import { test } from 'node:test';
import { rangees } from './rangees.ts';

const pose = (id: string, debutS: number, finS: number) => ({ id, debutS, finS });
const ids = (faites: { id: string }[][]) => faites.map((rangee) => rangee.map(({ id }) => id));

test('ceux qui se suivent tiennent sur une rangée', () => {
	assert.deepEqual(ids(rangees([pose('a', 0, 2), pose('b', 2, 4)])), [['a', 'b']]);
});
test('celui de devant est au-dessus de tous ceux qu’il croise, même si une rangée plus basse est libre', () => {
	assert.deepEqual(ids(rangees([pose('a', 0, 5), pose('b', 1, 3), pose('c', 4, 6)])), [['b', 'c'], ['a']]);
	assert.deepEqual(ids(rangees([pose('a', 0, 3), pose('b', 1, 6), pose('c', 4, 8)])), [['c'], ['b'], ['a']]);
});
