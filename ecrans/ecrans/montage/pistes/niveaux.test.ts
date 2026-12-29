import assert from 'node:assert/strict';
import { test } from 'node:test';
import { sonPret } from '../../../montage/son.ts';
import type { SonVu } from '../../../plateforme/contrat/SonVu.ts';
import { sonJoue } from './montageJoue.ts';
import { forceEntre, niveauxLus } from './niveaux.ts';
import { imageDeBande } from './peindrePlans.ts';

// Une seconde à −20 dB, puis une seconde au plus fort, −2 dB, puis le silence.
const lus = niveauxLus(new Uint8Array([...Array(100).fill(40), ...Array(100).fill(4), ...Array(100).fill(255)]));

test("l'onde se rapporte au moment le plus fort du son, et le silence est plat", () => {
	const son = { depart_s: 0, vitesse: 1 };
	assert.equal(forceEntre({ ...lus, etire: true }, son, 1, 1.03), 1);
	assert.ok(Math.abs(forceEntre({ ...lus, etire: true }, son, 0, 0.5) - 10 ** (-18 / 20)) < 1e-9);
	assert.equal(forceEntre({ ...lus, etire: true }, son, 2, 3), 0);
	assert.equal(forceEntre({ ...lus, etire: true }, son, 9, 9.1), 0, 'après la fin du fichier');
});
test('raccourci du début, un son montre la suite de son onde', () => {
	assert.equal(forceEntre({ ...lus, etire: true }, { depart_s: 1, vitesse: 1 }, 0, 0.02), 1);
});
test('accéléré, un son se lit au même endroit, déjà étiré ou pas encore', () => {
	const son = { depart_s: 1, vitesse: 2 };
	// Pas étiré : le départ est à 1 s du fichier. Étiré deux fois plus court : à 0,5 s, encore dans la seconde faible.
	assert.equal(forceEntre({ ...lus, etire: false }, son, 0, 0.02), 1);
	assert.ok(forceEntre({ ...lus, etire: true }, son, 0, 0.02) < 0.2);
	assert.equal(forceEntre({ ...lus, etire: false }, son, 0.5, 0.52), 0);
});

const vu = (vitesse: number, garder_hauteur = true): SonVu => ({ media: 'son', vitesse, garder_hauteur, adresse: '', niveaux: `${vitesse} ${garder_hauteur}` });
test('le son étiré sert dès qu’il est prêt, avec la hauteur voulue ; sinon celui d’origine', () => {
	const pret = (sons: SonVu[], suite: Parameters<typeof sonJoue>[3]) => { const { son, etire } = sonPret(sons, sonJoue('a', 0, 4, suite)); return [son?.niveaux, etire]; };
	assert.deepEqual(pret([vu(1), vu(2, false), vu(2)], { vitesse: 2 }), ['2 true', true]);
	assert.deepEqual(pret([vu(1), vu(2, false)], { vitesse: 2 }), ['1 true', false]);
	assert.deepEqual(pret([vu(1, false)], {}), ['1 false', true]);
	assert.deepEqual(pret([], {}), [undefined, false]);
});

test('une bande montre la dernière image prise, et s’arrête à ses bouts', () => {
	const bande = { adresse: '', pas_s: 0.5, colonnes: 25, nombre: 6, largeur: 54, hauteur: 96 };
	assert.deepEqual([0, 0.49, 0.5, 2.9, 40, -1].map((t) => imageDeBande(bande, t)), [0, 0, 1, 5, 5, 0]);
});
