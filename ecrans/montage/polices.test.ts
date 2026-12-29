import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { POLICES } from './polices.ts';

const dossier = new URL('../public/polices/', import.meta.url);

test('chaque police livrée a son fichier et sa licence, et rien d’autre ne part avec l’appli', () => {
	assert.deepEqual(readdirSync(dossier).sort(), POLICES.flatMap(({ cle }) => [`${cle}.txt`, `${cle}.woff2`]).sort());
	for (const { cle } of POLICES) {
		assert.equal(readFileSync(new URL(`${cle}.woff2`, dossier)).toString('latin1', 0, 4), 'wOF2', cle);
		assert.match(readFileSync(new URL(`${cle}.txt`, dossier), 'utf8'), /SIL Open Font License, Version 1\.1/i, cle);
	}
	assert.equal(POLICES[0].cle, 'inter');
});
