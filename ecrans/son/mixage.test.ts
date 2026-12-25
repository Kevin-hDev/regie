import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { BORD_S, finDe, gainA, pistesEntendues, type PartieBornee } from './mixage.ts';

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

// Le moteur lit ces deux fichiers aussi : ce que l'écran fait entendre et ce que la version finale contient ne divergent pas.
const vecteurs = (nom: string) => JSON.parse(readFileSync(new URL(`../../crates/commandes/src/pose/${nom}`, import.meta.url), 'utf8')).cas;

test('le mélange suit les vecteurs partagés avec le moteur', () => {
	const cas: { nom: string; parties: PartieBornee[]; instants: number[]; attendus: number[][] }[] = vecteurs('vecteurs-mixage.json');
	assert.equal(cas.length, 6);
	for (const { nom, parties, instants, attendus } of cas) {
		assert.deepEqual(parties.map((_, rang) => instants.map((t) => gainA(parties, rang, t).toFixed(6))), attendus.map((ligne) => ligne.map((gain) => gain.toFixed(6))), nom);
	}
});

test('le volume suit les vecteurs partagés avec le moteur', () => {
	const cas: { volume: PartieBornee['volume']; instants: number[]; attendus: number[] }[] = vecteurs('vecteurs-volume.json');
	assert.equal(cas.length, 3);
	for (const { volume, instants, attendus } of cas) {
		for (const [rang, instant] of instants.entries()) {
			// Au tout début d'une partie, le bord éteint tout : on le retire du calcul au lieu de l'éviter.
			const t = Math.max(instant, 1e-6);
			const db = 20 * Math.log10(gainA([{ debutS: 0, finS: 100, volume, fonduDebutS: 0, fonduFinS: 0 }], 0, t) / Math.min(1, t / BORD_S));
			assert.ok(Math.abs(db - attendus[rang]) < 1e-3, `à ${instant} s : ${db} au lieu de ${attendus[rang]}`);
		}
	}
});
