import assert from 'node:assert/strict';
import { test } from 'node:test';
import { gainDeBaisse, partDeBaisse } from './baisse.ts';
import { vecteurs } from './vecteurs.ts';

const proche = (valeur: number, attendue: number, nom = '') => assert.ok(Math.abs(valeur - attendue) < 1e-6, `${nom} : ${valeur} ≠ ${attendue}`);

test('la musique baisse sous la voix comme dans le moteur', () => {
	const { cas } = vecteurs<{ cas: { nom: string; voix: [number, number][]; parts: [number, number][] }[] }>('vecteurs-baisse.json');
	assert.ok(cas.length >= 5);
	for (const { nom, voix, parts } of cas) for (const [t, part] of parts) proche(partDeBaisse(voix, t), part, `${nom}, à ${t}`);
});

test('le réglage se compte en dB', () => {
	assert.equal(gainDeBaisse(12, 0), 1);
	proche(gainDeBaisse(20, 1), 0.1);
	proche(gainDeBaisse(20, 0.5), 10 ** -0.5);
});
