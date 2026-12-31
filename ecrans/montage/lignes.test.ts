import assert from 'node:assert/strict';
import { test } from 'node:test';
import { enLignes } from './lignes.ts';

/** Chaque signe a la même largeur : une ligne en loge `place`. */
const lire = (texte: string, place: number) => {
	const lignes = enLignes(texte, (morceau) => [...morceau].length <= place);
	assert.equal(lignes.map(({ debut, fin }) => texte.slice(debut, fin)).join('').replace(/\s/g, ''), texte.replace(/\s/g, ''), 'rien ne se perd');
	return lignes.map(({ debut, fin }) => texte.slice(debut, fin));
};

test('aux espaces, et là où la personne est passée à la ligne', () => {
	assert.deepEqual(lire('Des radis en 25 jours', 12), ['Des radis en', '25 jours']);
	assert.deepEqual(lire('Semer\nPuis arroser', 40), ['Semer', 'Puis arroser']);
	assert.deepEqual(lire('Semer\n\nArroser', 40), ['Semer', '', 'Arroser']);
	assert.deepEqual(lire('', 10), ['']);
	assert.deepEqual(lire('trois   espaces', 8), ['trois', 'espaces']);
});

test('la ponctuation du français reste avec son mot', () => {
	assert.deepEqual(lire('On sème quoi ?', 13), ['On sème', 'quoi ?']);
	assert.deepEqual(lire('Il dit « oui » tout bas', 9), ['Il dit', '« oui »', 'tout bas']);
	assert.deepEqual(lire('Il a 1\u00a0000 graines', 8), ['Il a', '1\u00a0000', 'graines']);
});

test('un mot plus long que la ligne se coupe entre deux caractères', () => {
	assert.deepEqual(lire('un anticonstitutionnellement là', 10), ['un', 'anticonsti', 'tutionnell', 'ement là']);
	assert.deepEqual(lire('abc', 0), ['a', 'b', 'c']);
	const famille = '👨‍👩‍👧‍👦';
	assert.deepEqual(lire(famille.repeat(3), 7), [famille, famille, famille]);
});

test('le chinois passe à la ligne à chaque caractère, sans commencer par une ponctuation', () => {
	assert.deepEqual(lire('收成在二十五天後開始', 4), ['收成在二', '十五天後', '開始']);
	assert.deepEqual(lire('收成在二，十五天', 4), ['收成在', '二，十五', '天']);
	assert.deepEqual(lire('我愛radis蘿蔔', 7), ['我愛radis', '蘿蔔']);
	assert.deepEqual(lire('他說「好」了', 3), ['他說', '「好」', '了']);
});
