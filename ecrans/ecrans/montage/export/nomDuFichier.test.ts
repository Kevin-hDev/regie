import assert from 'node:assert/strict';
import test from 'node:test';
import { nettoyer, nomDuFichier } from './nomDuFichier.ts';

test('un nom devient bon pour Mac et Windows, comme dans le moteur', () => {
	const cas = [
		['Facture été.pdf', 'Facture été.pdf'], ['../../x', '_._x'], ['.cache.png', 'cache.png'], ['a/b\\c:d.mp3', 'a_b_c_d.mp3'], ['NUL', '_NUL'], ['con.txt', '_con.txt'], ['fin. ', 'fin'],
		['', 'fichier'], ['...', 'fichier'], ['vue %03d.png', 'vue _03d.png'], ['a\u{202e}gpj.exe', 'agpj.exe'], ['e\u{301}te\u{301}.wav', 'été.wav'], ['une\nligne', 'une_ligne'],
	];
	for (const [voulu, attendu] of cas) assert.equal(nettoyer(voulu), attendu, JSON.stringify(voulu));
});

test('un nom trop long est coupé entre deux lettres, et garde son extension', () => {
	const coupe = nettoyer(`${'é'.repeat(300)}.jpeg`);
	assert.ok(coupe.endsWith('é.jpeg'), coupe);
	assert.ok(new TextEncoder().encode(coupe).length <= 200, coupe);
	assert.equal(nettoyer('🌱'.repeat(100)), '🌱'.repeat(45));
});

test('la version finale porte le nom choisi', () => {
	assert.equal(nomDuFichier('jardin'), 'jardin-finale.mp4');
	assert.equal(nomDuFichier('Semis, ép. 2'), 'Semis, ép. 2-finale.mp4');
});

test('un son seul dit ce qu’il est, sans passer pour la version finale', () => {
	assert.equal(nomDuFichier('jardin', 'm4a'), 'jardin-son.m4a');
	assert.equal(nomDuFichier('semis/avril', 'wav'), 'semis_avril-son.wav');
});
