import assert from 'node:assert/strict';
import { test } from 'node:test';
import { finDe, gainA, pistesEntendues, type PartieBornee } from './mixage.ts';

const partie: PartieBornee = { debutS: 0, finS: 10, volume: 0, fonduDebutS: 2, fonduFinS: 0 };
const proche = (valeur: number, attendue: number) => assert.ok(Math.abs(valeur - attendue) < 1e-6, `${valeur} ≠ ${attendue}`);

test('volume, fondu et bords d’une partie', () => {
	assert.equal(gainA([partie], 0, 0), 0);
	proche(gainA([partie], 0, 1), 0.5);
	proche(gainA([partie], 0, 5), 1);
	proche(gainA([{ ...partie, volume: -20 }], 0, 5), 0.1);
	proche(gainA([{ ...partie, volume: [{ t: 0, db: 0 }, { t: 10, db: -40 }] }], 0, 5), 0.1);
});

test('deux parties qui se chevauchent se croisent à puissance égale', () => {
	const parties = [{ ...partie, fonduDebutS: 0 }, { ...partie, debutS: 8, finS: 18, fonduDebutS: 0 }];
	proche(gainA(parties, 0, 9) ** 2 + gainA(parties, 1, 9) ** 2, 1);
});

test('la fin d’une partie et les pistes entendues', () => {
	assert.equal(finDe({ debutS: 2, departS: 0, dureeS: null, vitesse: 1 }, 5, 60), 7);
	assert.equal(finDe({ debutS: 2, departS: 0, dureeS: 100, vitesse: 1 }, 200, 30), 30);
	assert.deepEqual(pistesEntendues([{ coupee: true, parties: [] }, { coupee: false, parties: [] }]), []);
});
