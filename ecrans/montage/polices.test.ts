import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
// @ts-expect-error : un module de vérification, sans types.
import { tableWoff2 } from '../../verifs/rien-de-prive.mjs';
import { POLICES } from './polices.ts';

const dossier = new URL('../public/polices/', import.meta.url);

test('chaque police livrée a son fichier et sa licence, et rien d’autre ne part avec l’appli', () => {
	assert.deepEqual(readdirSync(dossier).sort(), POLICES.flatMap(({ cle, gras }) => [`${cle}.txt`, `${cle}.woff2`, ...(gras ? [`${cle}-gras.woff2`] : [])]).sort());
	for (const { cle, licence, gras } of POLICES) {
		for (const nom of gras ? [cle, `${cle}-gras`] : [cle]) assert.equal(readFileSync(new URL(`${nom}.woff2`, dossier)).toString('latin1', 0, 4), 'wOF2', nom);
		assert.match(readFileSync(new URL(`${cle}.txt`, dossier), 'utf8'), licence ? /Apache License\s+Version 2\.0/ : /SIL Open Font License, Version 1\.1/i, cle);
	}
	assert.equal(new Set(POLICES.map(({ cle }) => cle)).size, POLICES.length);
	assert.equal(POLICES[0].cle, 'inter');
});

// Ce qu'une vidéo courte en français, en espagnol ou en italien écrit couramment.
const CONTROLE = 'éèêëàâùûüôöîïçœæÉÈÊÀÇŒ«»…’—€0123456789!?%áíóúñ¿¡ÁÍÓÚÑìòÌÒ';

/** Les caractères qu'une police sait dessiner, lus dans sa table « cmap » (formats 4 et 12). */
function sait(octets: Buffer): Set<number> {
	const { table } = tableWoff2(octets, 0);
	const connus = new Set<number>();
	const ajouter = (debut: number, fin: number) => { for (let code = debut; code <= fin; code++) connus.add(code); };
	for (let rang = 0; rang < table.readUInt16BE(2); rang++) {
		const ou = table.readUInt32BE(8 + 8 * rang);
		const format = table.readUInt16BE(ou);
		if (format === 12) for (let n = 0; n < table.readUInt32BE(ou + 12); n++) ajouter(table.readUInt32BE(ou + 16 + 12 * n), table.readUInt32BE(ou + 20 + 12 * n));
		if (format === 4) {
			const double = table.readUInt16BE(ou + 6);
			for (let n = 0; n < double; n += 2) ajouter(table.readUInt16BE(ou + 16 + double + n), table.readUInt16BE(ou + 14 + n));
		}
	}
	return connus;
}

test('chaque police livrée sait écrire le français, l’espagnol et l’italien', () => {
	for (const { cle, gras } of POLICES) {
		for (const nom of gras ? [cle, `${cle}-gras`] : [cle]) {
			const connus = sait(readFileSync(new URL(`${nom}.woff2`, dossier)));
			assert.equal([...CONTROLE].filter((lettre) => !connus.has(lettre.codePointAt(0)!)).join(''), '', nom);
		}
	}
});
