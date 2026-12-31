import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { SousTitres } from '../plateforme/contrat/SousTitres.ts';
import { groupeA, motsDits } from './motsDits.ts';
import { MONTAGE_NEUTRE } from './neutre.ts';
import type { PhraseVue } from './sousTitres.ts';

/** Un mot par seconde, à partir de 1 s, dans une phrase qui commence à 0,5. */
const phrase = (texte: string): PhraseVue => {
	const mots = texte.split(' ').map((mot, rang) => ({ texte: mot, debut_s: rang + 1, fin_s: rang + 2 }));
	return { media: 'm', id: 'p', debut_s: 0.5, fin_s: mots.length + 1, mots, ecrits: { rang: 0, nombre: mots.length, debut_s: 0.5, fin_s: mots.length + 1 } };
};
const SEPT = phrase('un deux trois quatre cinq six sept');
const TROIS = phrase('semer puis arroser');
const reglages = (style: Partial<SousTitres['style']> = {}, mot_par_mot = false): SousTitres => ({ ...MONTAGE_NEUTRE.sous_titres, mot_par_mot, style: { ...MONTAGE_NEUTRE.sous_titres.style, ...style } });
const ACCENT = { couleur: '#ffcc00', cadre: null, agrandi: false, reste: false };
const montres = (auPlus: number | null, t: number) => groupeA(SEPT, auPlus, t).map(({ texte }) => texte).join(' ');

test('les mots se partagent en parts égales, et chacune reste jusqu’au premier mot de la suivante', () => {
	assert.equal(montres(null, 3), 'un deux trois quatre cinq six sept');
	assert.deepEqual([0.6, 3.9, 4, 5.9, 6, 9].map((t) => montres(3, t)), ['un deux trois', 'un deux trois', 'quatre cinq', 'quatre cinq', 'six sept', 'six sept']);
	assert.equal(montres(1, 4.5), 'quatre');
	assert.equal(montres(6, 1), 'un deux trois quatre');
});

test('sans effet ni accent, une phrase entière s’écrit comme avant', () => {
	assert.deepEqual(motsDits(TROIS, reglages(), 0.5), { texte: 'semer puis arroser', vus: 3, opacite: 1 });
});

test('mot par mot : rien avant le premier, puis chacun paraît, d’un coup ou en fondu', () => {
	assert.equal(motsDits(TROIS, reglages({}, true), 0.9), null);
	assert.equal(motsDits(TROIS, reglages({}, true), 2)?.vus, 2);
	const fondus = [2, 2.03, 2.06, 2.1, 2.9].map((t) => motsDits(TROIS, reglages({ fondu_mots: true }, true), t)!.vus);
	assert.ok(fondus[0] > 1 && fondus[0] < 2, `${fondus}`);
	assert.deepEqual([...fondus].sort((a, b) => a - b), fondus);
	assert.ok(fondus.every((vus) => vus <= 2), 'jamais au-delà');
	assert.equal(fondus.at(-1), 2);
});

test('le mot dit est seul accentué, et celui d’avant s’éteint pendant que le sien s’allume', () => {
	const dits = (t: number, reste = false) => motsDits(TROIS, reglages({ fondu_mots: true, accent: { ...ACCENT, reste } }), t)!.dits;
	assert.deepEqual(dits(0.6), [0, 0, 0]);
	assert.deepEqual(dits(1.5), [1, 0, 0]);
	assert.deepEqual(dits(2.5), [0, 1, 0]);
	assert.deepEqual(dits(3.5, true), [1, 1, 1]);
	const [avant, ici] = dits(2.03)!;
	assert.ok(avant > 0 && avant < 1 && Math.abs(avant + ici - 1) < 1e-9, `${avant} ${ici}`);
	assert.equal(motsDits(TROIS, reglages({ accent: { ...ACCENT, couleur: null } }), 2)!.dits, undefined);
});

test('une image ne se récrit pas quand rien ne change : entre deux mots, la même valeur', () => {
	const ici = (t: number) => JSON.stringify(motsDits(SEPT, reglages({ fondu_mots: true, mots_affiches: 3, accent: ACCENT }, true), t));
	assert.equal(new Set([2.2, 2.4, 2.6, 2.99].map(ici)).size, 1);
	const pendant = new Set(Array.from({ length: 60 }, (_, rang) => ici(2 + rang / 600)));
	assert.ok(pendant.size <= 6, `${pendant.size} images pour un fondu`);
});
