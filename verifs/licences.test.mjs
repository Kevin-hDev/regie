import assert from 'node:assert/strict';
import { test } from 'node:test';
import { assembler, texteType } from './licences.mjs';

const TYPES = { MIT: 'texte MIT', 'Apache-2.0': 'texte Apache', 'MPL-2.0': 'texte MPL' };
const brique = (nom, champs) => ({ groupe: 'Briques Rust', nom, version: '1.0.0', licence: 'MIT', auteurs: [], textes: [], ...champs });

test('parmi plusieurs licences, MIT, sinon Apache, sinon la première qui a son texte type', () => {
	assert.equal(texteType('Zlib OR Apache-2.0 OR MIT', TYPES), 'texte MIT');
	assert.equal(texteType('MIT/Apache-2.0', TYPES), 'texte MIT');
	assert.equal(texteType('Zlib OR (Apache-2.0)', TYPES), 'texte Apache');
	assert.equal(texteType('Zlib OR MPL-2.0', TYPES), 'texte MPL');
	assert.equal(texteType('Zlib', TYPES), null);
	assert.equal(texteType('MIT AND Unicode-3.0', TYPES), null);
});

test('un même texte n’est écrit qu’une fois, précédé de toutes ses briques', () => {
	const fichier = assembler([
		brique('zeta', { textes: ['commun\r\n'] }),
		brique('alpha', { textes: ['commun', 'à part'] }),
		brique('react', { groupe: 'Briques JavaScript', textes: ['commun\n'] }),
	], TYPES);
	assert.equal(fichier.split('commun').length, 2);
	assert.match(fichier, /alpha 1\.0\.0, zeta 1\.0\.0, react 1\.0\.0\n\ncommun/);
	assert.match(fichier, /Briques Rust\n\nalpha 1\.0\.0 — MIT\nzeta 1\.0\.0 — MIT\n\nBriques JavaScript\n\nreact/);
});

test('une brique sans fichier reçoit le texte type, précédé de ses auteurs', () => {
	const fichier = assembler([brique('objc', { auteurs: ['Mads <m@exemple.org>'] }), brique('unic', {})], TYPES);
	assert.match(fichier, /objc 1\.0\.0 \(auteurs : Mads <m@exemple\.org>\), unic 1\.0\.0\n\ntexte MIT/);
});

test('ni fichier ni texte type : on refuse en nommant la brique', () => {
	assert.throws(() => assembler([brique('obscure', { licence: 'WTFPL' })], TYPES), /obscure 1\.0\.0/);
	assert.throws(() => assembler([brique('muette', { licence: undefined })], TYPES), /muette/);
});
